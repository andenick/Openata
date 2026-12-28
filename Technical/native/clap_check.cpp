// Exercise the actual packaged CLAP binary, including the host's sparse ID path.
#include <clap/clap.h>
#include <clap/ext/remote-controls.h>
#include <cassert>
#include <algorithm>
#include <array>
#include <iterator>
#include <cstdlib>
#include <clap/ext/state.h>
#include <clap/ext/tail.h>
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

// A host can reset while processing and send the next attack immediately.
static float play_block(const clap_plugin_t *p, bool retrigger) {
    const unsigned frames = retrigger ? 1024 : 2048;
    assert(p->activate(p, 48000, 1, frames));
    assert(p->start_processing(p));
    float left[2048]{}, right[2048]{};
    float *stereo[] = {left, right};
    clap_audio_buffer_t buffer{};
    buffer.data32 = stereo;
    buffer.channel_count = 2;
    std::vector<clap_event_note_t> notes(retrigger ? 8 : 1);
    for (unsigned i=0; i<notes.size(); ++i) {
        auto &n = notes[i];
        n.header.type = CLAP_EVENT_NOTE_ON;
        n.header.size = sizeof n;
        n.channel = 1 + i;
        n.note_id = 10 + i;
        n.key = retrigger ? 48 + i : 60;
        n.velocity = retrigger ? 1.0 : 0.8;
    }
    clap_input_events_t input{};
    input.ctx = &notes;
    input.size = [](const clap_input_events_t *e) {
        return uint32_t(static_cast<const std::vector<clap_event_note_t> *>(e->ctx)->size());
    };
    input.get = [](const clap_input_events_t *e, uint32_t i) {
        const auto &v = *static_cast<const std::vector<clap_event_note_t> *>(e->ctx);
        return i < v.size() ? &v[i].header : nullptr;
    };
    clap_output_events_t output{};
    output.try_push = [](const clap_output_events_t *, const clap_event_header_t *) { return true; };
    clap_process_t block{};
    block.frames_count = frames;
    block.audio_outputs = &buffer;
    block.audio_outputs_count = 1;
    block.in_events = &input;
    block.out_events = &output;
    float peak = 0;
    for (unsigned k=0; k<=(unsigned)retrigger; ++k) {
        if (k) p->reset(p);
        block.steady_time = k * frames;
        assert(p->process(p, &block) != CLAP_PROCESS_ERROR);
        peak = 0;
        for (const auto channel : stereo) {
            for (unsigned i=0; i<frames; ++i) {
                assert(std::isfinite(channel[i]));
                peak = std::max(peak, std::abs(channel[i]));
            }
        }
        if (retrigger) {
            printf("CLAP Chip Synth %s peak %.6f\n", k ? "retrigger" : "attack", peak);
            assert(peak > 0.1f && peak <= 1.f);
        }
    }
    p->stop_processing(p);
    p->deactivate(p);
    return peak;
}

// Deliberately use short reads and writes so host state must survive stream boundaries.
struct Project {
    const clap_plugin_t *p;
    const clap_plugin_state_t *state;
    explicit Project(const clap_plugin_t *plugin)
        : p(plugin), state(static_cast<const clap_plugin_state_t *>(p->get_extension(p, CLAP_EXT_STATE))) {
        assert(state);
    }
    bool load(const std::string &text) const {
        struct Reader { const std::string &data; size_t i; } cursor{text, 0};
        clap_istream_t stream{&cursor, [](const clap_istream_t *s, void *buf, uint64_t size) -> int64_t {
            auto &c = *static_cast<Reader *>(s->ctx);
            auto n = std::min<uint64_t>({size, 71, c.data.size() - c.i});
            memcpy(buf, c.data.data() + c.i, n);
            c.i += n;
            return n;
        }};
        return state->load(p, &stream);
    }
    std::string save() const {
        std::string text;
        clap_ostream_t stream{&text, [](const clap_ostream_t *s, const void *buf, uint64_t size) -> int64_t {
            auto n = std::min<uint64_t>(size, 61);
            static_cast<std::string *>(s->ctx)->append(static_cast<const char *>(buf), n);
            return n;
        }};
        assert(state->save(p, &stream));
        return text;
    }
};

// Recall a recording from short host reads. The test waveform is digital silence.
// Clearing it must make the built-in piano audible again on the next activation.
static void check_recording(const clap_plugin_t *p) {
    Project project(p);
    auto load = [&](const std::string &text) { return project.load(text); };
    auto save = [&]() { return project.save(); };
    auto peak = [&]() { return play_block(p, false); };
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
    for (const char *params : {"{}", "{\"mode\":7}"}) {
        assert(load("{\"plugin\":\"sampler\",\"params\":{\"mode\":1,\"start\":0.77},\"embedded_wav\":\"" + wave + "\"}"));
        assert(peak() == 0);
        assert(load(std::string("{\"plugin\":\"sampler\",\"params\":") + params + "}"));
        assert(save() == original);
    }
    puts("CLAP Sampler playback, recording recall and legacy bank reset passed");
}

// A steady stereo input makes the Tremolo mode's eighth notes visible directly
// in the output. The host jumps from a crest to a trough and changes tempo 307
// samples into one buffer. Compare with a host that splits at the same sample.
static clap_event_transport_t transport(double bpm, double beat, uint32_t time = 0) {
    clap_event_transport_t t{};
    t.header.size = sizeof t;
    t.header.type = CLAP_EVENT_TRANSPORT;
    t.header.time = time;
    t.flags = CLAP_TRANSPORT_HAS_TEMPO | CLAP_TRANSPORT_HAS_BEATS_TIMELINE |
              CLAP_TRANSPORT_HAS_TIME_SIGNATURE | CLAP_TRANSPORT_IS_PLAYING;
    t.tempo = bpm;
    t.song_pos_beats = std::llround(beat * CLAP_BEATTIME_FACTOR);
    t.tsig_num = 4;
    t.tsig_denom = 4;
    t.bar_number = int32_t(beat / 4);
    t.bar_start = int64_t(t.bar_number) * 4 * CLAP_BEATTIME_FACTOR;
    return t;
}

using Transition = std::array<float, 1024>;
static Transition measure_clock(const clap_plugin_t *p, unsigned rate, bool split, bool manual) {
    constexpr unsigned offset = 307;
    const unsigned jump = rate + offset;
    constexpr unsigned sizes[] = {37, 256, 511, 64, 1024, 1, 128};
    float left[1024], right[1024], a[1024], b[1024];
    float *in[] = {left, right}, *out[] = {a, b};
    clap_audio_buffer_t source{}, result{};
    source.channel_count = result.channel_count = 2;
    source.data32 = in;
    result.data32 = out;
    auto change = transport(150, 2.25, offset);
    clap_input_events_t events{};
    events.size = [](const clap_input_events_t *e) { return e->ctx ? 1u : 0u; };
    events.get = [](const clap_input_events_t *e, uint32_t i) {
        return e->ctx && i == 0 ? &static_cast<const clap_event_transport_t *>(e->ctx)->header : nullptr;
    };
    clap_output_events_t output{};
    output.try_push = [](const clap_output_events_t *, const clap_event_header_t *) { return true; };
    clap_process_t block{};
    block.audio_inputs_count = block.audio_outputs_count = 1;
    block.audio_inputs = &source;
    block.audio_outputs = &result;
    block.in_events = &events;
    block.out_events = &output;
    Transition transition{};
    unsigned edges[16]{}, count = 0;
    float prev = 0;
    assert(p->activate(p, rate, 1, 1024));
    p->reset(p);
    assert(p->start_processing(p));
    for (unsigned at = 0, k = 0; at < 2 * rate; ++k) {
        unsigned n = std::min(sizes[k % std::size(sizes)], 2 * rate - at);
        if (at < rate) n = std::min(n, rate - at);
        if (at == rate) n = split ? offset : 1024;
        if (at == jump) n = 1024 - offset;
        auto t = at < jump ? transport(120, 2.0 * at / rate)
                           : transport(150, 2.25 + 2.5 * (at - jump) / rate);
        events.ctx = !split && at == rate ? &change : nullptr;
        block.steady_time = at;
        block.frames_count = n;
        block.transport = &t;
        std::fill_n(left, n, 0.25f);
        std::fill_n(right, n, 0.25f);
        std::fill_n(a, n, NAN);
        std::fill_n(b, n, NAN);
        assert(p->process(p, &block) != CLAP_PROCESS_ERROR);
        for (unsigned i = 0; i < n; ++i) {
            unsigned frame = at + i;
            assert(std::isfinite(a[i]) && std::isfinite(b[i]));
            if (frame >= rate && frame < rate + transition.size()) transition[frame - rate] = a[i];
            if (frame > rate / 10 && prev < 0.125f && a[i] >= 0.125f) {
                assert(count < std::size(edges));
                edges[count++] = frame;
            }
            prev = a[i];
        }
        at += n;
    }
    p->stop_processing(p);
    p->deactivate(p);

    // Eighth-note period = sample rate * 30 / BPM. In manual mode even the
    // interval spanning the host's beat jump must stay on the 90 BPM grid.
    unsigned before = 0, after = 0;
    for (unsigned i = 1; i < count; ++i) {
        if (!manual && edges[i - 1] < jump && edges[i] >= jump) continue;
        const double bpm = manual ? 90 : (edges[i] < jump ? 120 : 150);
        const unsigned interval = edges[i] - edges[i - 1];
        if (std::abs(interval - rate * 30.0 / bpm) > 2)
            fprintf(stderr, "At %u Hz expected %.0f BPM, observed %.3f BPM\n", rate, bpm, rate * 30.0 / interval);
        assert(std::abs(interval - rate * 30.0 / bpm) <= 2);
        if (edges[i] < jump) ++before;
        else ++after;
    }
    assert(before >= 2 && after >= 2);
    return transition;
}

static void check_clock(const clap_plugin_t *p) {
    Project project(p);
    // Length is the normalized list index, 9/21 for an eighth note in Tremolo.
    const std::string base = R"({"plugin":"volume-shaper","params":{"mode":1,"shape":0.5,)"
                             R"("length":0.42857142857142855,"depth":1,"pan":-1,"offset":0,"output":0})";
    const auto follow = base + "}";
    const auto manual = base + R"(,"clock":{"follow":false,"bpm":90.0,"numerator":3,"denominator":4}})";
    for (unsigned rate : {44100u, 48000u, 96000u}) {
        assert(project.load(follow));
        assert(project.save().find("\"clock\"") == std::string::npos);
        auto reference = measure_clock(p, rate, true, false);
        auto event = measure_clock(p, rate, false, false);
        assert(reference[306] > 0.18f && reference.back() < 0.05f);
        for (unsigned i = 0; i < event.size(); ++i) {
            if (std::abs(reference[i] - event[i]) >= 1e-5f)
                fprintf(stderr, "Transport mismatch at %u Hz frame %u, split %.7f, event %.7f\n",
                        rate, i, reference[i], event[i]);
            assert(std::abs(reference[i] - event[i]) < 1e-5f);
        }
        assert(project.load(manual));
        auto saved = project.save();
        for (auto field : {"\"clock\":", "\"follow\":false", "\"bpm\":90", "\"numerator\":3", "\"denominator\":4"})
            assert(saved.find(field) != std::string::npos);
        assert(project.load(follow));
        assert(project.save().find("\"clock\"") == std::string::npos);
        assert(project.load(saved));
        assert(project.save() == saved);
        measure_clock(p, rate, false, true);
        printf("CLAP Tremolo at %u Hz followed 120 to 150 BPM at frame 307 and recalled manual 90 BPM\n", rate);
    }
    // Invalid timing must leave the previous sound and local clock intact.
    const auto previous = project.save();
    assert(!project.load(R"({"plugin":"volume-shaper","params":{},"clock":{"follow":false,"bpm":90,"numerator":3,"denominator":0}})"));
    assert(project.save() == previous);
    assert(project.load(base + R"(,"clock":{"follow":true}})"));
    assert(project.save().find("\"clock\"") == std::string::npos);
}

// A short stereo test for the optional serial effects insert.
static std::array<float,254> stack_audio(const clap_plugin_t *p, bool dry=false) {
    float left[127], right[127], a[127], b[127];
    float *in[] = {left, right}, *out[] = {a, b};
    clap_audio_buffer_t source{}, result{};
    source.channel_count = result.channel_count = 2;
    source.data32 = in;
    result.data32 = out;
    clap_input_events_t events{};
    events.size = [](const clap_input_events_t *e) { return e->ctx ? 1u : 0u; };
    events.get = [](const clap_input_events_t *e, uint32_t i) {
        return e->ctx && i == 0 ? &static_cast<const clap_event_transport_t *>(e->ctx)->header : nullptr;
    };
    clap_output_events_t output{};
    output.try_push = [](const clap_output_events_t *, const clap_event_header_t *) { return true; };
    clap_process_t block{};
    block.audio_inputs_count = block.audio_outputs_count = 1;
    block.audio_inputs = &source;
    block.audio_outputs = &result;
    block.in_events = &events;
    block.out_events = &output;
    assert(p->activate(p,44100,1,127));
    auto *tail = static_cast<const clap_plugin_tail_t *>(p->get_extension(p,CLAP_EXT_TAIL));
    assert(tail && tail->get(p) == 240u * 44100u);
    p->reset(p);
    assert(p->start_processing(p));
    auto t = transport(137.25, 0);
    block.transport = &t;
    block.frames_count = 127;
    for (int i=0;i<127;++i) {
        left[i] = 0.37f * std::sin(i * 0.25f);
        right[i] = -0.5f * left[i];
    }
    assert(p->process(p,&block)!=CLAP_PROCESS_ERROR);
    std::array<float,254> samples;
    float diff = 0;
    for (int i=0;i<127;++i) {
        assert(std::isfinite(a[i]) && std::isfinite(b[i]));
        samples[2*i] = a[i];
        samples[2*i+1] = b[i];
        diff += std::abs(left[i]-a[i]) + std::abs(right[i]-b[i]);
    }
    assert(dry ? diff < 0.001f : diff > 0.01f);
    p->stop_processing(p);
    p->deactivate(p);
    return samples;
}

static void check_stack(const clap_plugin_t *p) {
    Project state(p);
    // A and C both use Drive. Put Low pass (B) ahead of A and recall.
    const std::string params = R"({"plugin":"fx-stack","params":{"a_effect":0,"b_effect":1,"c_effect":0,)"
        R"("a_mix":1,"b_mix":1,"c_mix":1,"d_on":0,"e_on":0,"f_on":0,"order":)";
    assert(state.load(params + "0}}"));
    const auto first = stack_audio(p);
    assert(state.load(params + "120}}"));
    const auto second = stack_audio(p);
    assert(first != second);
    const auto saved = state.save();
    assert(state.load(R"({"plugin":"fx-stack","params":{"mix":0}})"));
    stack_audio(p,true);
    assert(state.load(saved));
    assert(stack_audio(p)==second);
    puts("CLAP FX Stack repeated effects, reordering, dry path and recall passed");
}

int main(int argc, char **argv) {
    const bool stack = argc==3 && !strcmp(argv[2],"--stack");
    if (argc!=2 && !stack) return 2;
    void *lib=dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (!lib) return fprintf(stderr,"%s\n",dlerror()),1;
    const auto entry=static_cast<const clap_plugin_entry_t *>(dlsym(lib,"clap_entry"));
    assert(entry && entry->init(argv[1]));
    const auto f=static_cast<const clap_plugin_factory_t *>(entry->get_factory(CLAP_PLUGIN_FACTORY_ID));
    assert(f && f->get_plugin_count(f)==(stack ? 1u : 54u));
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
        const auto extra = std::getenv("OPENATA_STACK_REMOTE_PAGES");
        const bool pedals = stack && extra && !strcmp(extra,"1");
        assert(n>=8 && n<=64 && remote->count(p)==(n+7)/8+(pedals ? 6 : 0));
        if (pedals) {
            for (unsigned j=0; j<6; ++j) {
                clap_remote_controls_page_t page{};
                assert(remote->get(p,5+j,&page) && page.page_id==0x100+j);
                assert(page.page_name==std::string("Pedal ")+char('A'+j));
                unsigned base=1090+40*j;
                const clap_id want[8]={base,base+20,base+30,1000+10*j,base+10,
                                       CLAP_INVALID_ID,CLAP_INVALID_ID,CLAP_INVALID_ID};
                assert(std::equal(want,want+8,page.param_ids));
            }
        }
        if (stack) assert(!strcmp(d->id,"org.openata.fx-stack") && n==33);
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
        if (!strcmp(d->id,"org.openata.chip-synth")) play_block(p, true);
        if (!strcmp(d->id,"org.openata.volume-shaper")) check_clock(p);
        if (stack) check_stack(p);
        p->destroy(p);
    }
    entry->deinit();
    dlclose(lib);
    printf("%zu CLAP devices, %u host controls and remote positions checked\n",names.size(),total);
}
