// Exercise the actual packaged CLAP binary, including the host's sparse ID path.
#include <clap/clap.h>
#include <clap/ext/remote-controls.h>
#include <cassert>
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
        p->destroy(p);
    }
    entry->deinit();
    dlclose(lib);
    printf("%zu CLAP devices, %u host controls and remote positions checked\n",names.size(),total);
}
