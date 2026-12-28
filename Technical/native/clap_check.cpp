// Exercise the actual packaged CLAP binary, including the host's sparse ID path.
#include <clap/clap.h>
#include <clap/ext/remote-controls.h>
#include <cassert>
#include <algorithm>
#include <cstdlib>
#include <clap/ext/state.h>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <dlfcn.h>
#include <set>
#include <string>
#include <vector>

static void noop(const clap_host_t *) {}
static void exercise(const clap_plugin_t *p, const clap_plugin_params_t *params) {
    // Some hosts deliver the edited knob before Mode at the same timestamp.
    // Apply the edit to Phase. Analogue should still remember its cutoff.
    clap_event_param_value_t batch[2] = {};
    for (auto &x : batch) {
        x.header.size = sizeof x;
        x.header.type = CLAP_EVENT_PARAM_VALUE;
        x.note_id = x.port_index = x.channel = x.key = -1;
    }
    batch[0].param_id = 1010;
    batch[0].value = 0.727;
    batch[1].param_id = 990;
    batch[1].value = 1;
    clap_input_events_t in{};
    in.ctx = batch;
    in.size = [](const clap_input_events_t *) { return 2u; };
    in.get = [](const clap_input_events_t *e, uint32_t i) {
        const auto v = static_cast<const clap_event_param_value_t *>(e->ctx);
        return i < 2 ? &v[i].header : nullptr;
    };
    clap_output_events_t out{};
    out.try_push = [](const clap_output_events_t *, const clap_event_header_t *) { return true; };
    auto read = [&](clap_id id) {
        double value = -100;
        assert(params->get_value(p, id, &value));
        return value;
    };
    const double initial = read(1010);
    params->flush(p, &in, &out);
    assert(read(990) == 1 && std::abs(read(1010)-0.727) < 1e-6);
    batch[0].param_id = 990;
    batch[0].value = 0;
    in.size = [](const clap_input_events_t *) { return 1u; };
    params->flush(p, &in, &out);
    assert(read(990) == 0 && read(1010)==initial);
    batch[0].value = 7;
    params->flush(p, &in, &out);
    assert(read(990)==0);
}

// Recall a recording from short host reads. The test waveform is digital silence.
// Clearing it must make the built-in piano audible again on the next activation.
static void check_recording(const clap_plugin_t *p) {
    auto state = static_cast<const clap_plugin_state_t *>(p->get_extension(p, CLAP_EXT_STATE));
    assert(state);
    auto load = [&](const std::string &text) {
        struct Reader { const std::string &data; size_t i; } cursor{text, 0};
        clap_istream_t stream{&cursor, [](const clap_istream_t *s, void *buf, uint64_t size) -> int64_t {
            auto &c = *static_cast<Reader *>(s->ctx);
            auto n = std::min<uint64_t>({size, 71, c.data.size() - c.i});
            memcpy(buf, c.data.data() + c.i, n);
            c.i += n;
            return n;
        }};
        return state->load(p, &stream);
    };
    auto save = [&]() {
        std::string text;
        clap_ostream_t stream{&text, [](const clap_ostream_t *s, const void *buf, uint64_t size) -> int64_t {
            auto n = std::min<uint64_t>(size, 61);
            static_cast<std::string *>(s->ctx)->append(static_cast<const char *>(buf), n);
            return n;
        }};
        assert(state->save(p, &stream));
        return text;
    };
    auto peak = [&]() {
        assert(p->activate(p, 48000, 1, 2048));
        assert(p->start_processing(p));
        float left[2048]{}, right[2048]{};
        float *stereo[] = {left, right};
        clap_audio_buffer_t buffer{};
        buffer.data32 = stereo;
        buffer.channel_count = 2;
        clap_event_note_t note{};
        note.header.type = CLAP_EVENT_NOTE_ON;
        note.header.size = sizeof note;
        note.channel = 1;
        note.note_id = 10;
        note.key = 60;
        note.velocity = 0.8;
        clap_input_events_t input{};
        input.ctx = &note;
        input.size = [](const clap_input_events_t *) { return 1u; };
        input.get = [](const clap_input_events_t *e, uint32_t i) {
            return i == 0 ? &static_cast<const clap_event_note_t *>(e->ctx)->header : nullptr;
        };
        clap_output_events_t output{};
        output.try_push = [](const clap_output_events_t *, const clap_event_header_t *) { return true; };
        clap_process_t block{};
        block.frames_count = 2048;
        block.audio_outputs = &buffer;
        block.audio_outputs_count = 1;
        block.in_events = &input;
        block.out_events = &output;
        assert(p->process(p, &block) != CLAP_PROCESS_ERROR);
        p->stop_processing(p);
        p->deactivate(p);
        float value = 0;
        for (auto x : left) {
            assert(std::isfinite(x));
            value = std::max(value, std::abs(x));
        }
        return value;
    };
    // 4096 mono frames at 48 kHz. One project, one recording, no external path.
    auto original = save();
    const std::string wave = "524946462420000057415645666d7420100000000100010080bb000000770100020010006461746100200000" + std::string(16384, '0');
    assert(load("{\"plugin\":\"sampler\",\"params\":{},\"embedded_wav\":\"" + wave + "\"}"));
    auto restored = save();
    assert(restored.find(wave) != std::string::npos && peak() == 0);
    assert(!load("{\"plugin\":\"sampler\",\"params\":{},\"embedded_wav\":\"0f\"}"));
    assert(save() == restored);
    assert(load(original) && save().find("embedded_wav") == std::string::npos);
    if (!std::getenv("OPENATA_SAMPLER_WAV")) assert(peak() > 0.01);
    assert(load(restored) && peak() == 0);
    puts("CLAP Sampler playback and recording recall passed");
}

int main(int argc, char **argv) {
    if (argc!=2) return 2;
    void *lib=dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (!lib) return fprintf(stderr,"%s\n",dlerror()),1;
    const auto entry=static_cast<const clap_plugin_entry_t *>(dlsym(lib,"clap_entry"));
    assert(entry && entry->init(argv[1]));
    const auto f=static_cast<const clap_plugin_factory_t *>(entry->get_factory(CLAP_PLUGIN_FACTORY_ID));
    assert(f && f->get_plugin_count(f)==54);
    clap_host_t host{CLAP_VERSION, nullptr,"Openata check","Openata","","1",
        [](const clap_host_t *,const char *) -> const void *{return nullptr;},noop,noop,noop};
    std::set<std::string> names;
    unsigned total=0;
    for (unsigned i=0; i<f->get_plugin_count(f); ++i) {
        const auto d=f->get_plugin_descriptor(f,i);
        assert(d && std::string(d->id).rfind("org.openata.",0)==0 && names.insert(d->id).second);
        const auto p=f->create_plugin(f,&host,d->id);
        assert(p && p->init(p));
        const auto params=static_cast<const clap_plugin_params_t *>(p->get_extension(p, CLAP_EXT_PARAMS));
        const auto remote=static_cast<const clap_plugin_remote_controls_t *>(p->get_extension(p, CLAP_EXT_REMOTE_CONTROLS));
        assert(params && remote);
        unsigned n=params->count(p);
        assert(n>=8 && n<=64 && remote->count(p)==(n+7)/8);
        clap_id next=1000;
        for (unsigned j=0; j<n; ++j) {
            clap_param_info_t info{};
            clap_remote_controls_page_t page{};
            assert(params->get_info(p,j,&info));
            assert(remote->get(p,j/8,&page) && page.param_ids[j%8]==info.id);
            if (info.id==990) assert(j==8);
            else {assert(info.id==next); next+=10;}
            double x;
            char buf[256];
            assert(params->get_value(p,info.id,&x) && std::isfinite(x));
            assert(params->value_to_text(p,info.id,x,buf,sizeof buf) && buf[0]);
            ++total;
        }
        double ignored;
        assert(!params->get_value(p,0,&ignored));
        if (!strcmp(d->id,"org.openata.synth")) exercise(p,params);
        if (!strcmp(d->id,"org.openata.sampler")) check_recording(p);
        p->destroy(p);
    }
    entry->deinit();
    dlclose(lib);
    printf("%zu CLAP devices, %u host controls and remote positions checked\n",names.size(),total);
}
