// A second small VST3 host, for one question: does the finished file behave the same on Windows and Linux?
//
// usage: probe <bundle.vst3> ids                     slug-less list: ID, name, category, buses, parameters
//        probe <bundle.vst3> play FOLDER [name ...]  plays each plugin, writes FOLDER/<name>.f32, checks the saved state
//        probe <bundle.vst3> window FOLDER [name ...]   Windows only: opens each plugin's window, writes FOLDER/<name>.bmp
//        probe <bundle.vst3> load N                  loads and unloads the file N times
#include "pluginterfaces/base/funknownimpl.h"
#include "pluginterfaces/gui/iplugview.h"
#include "pluginterfaces/vst/ivstaudioprocessor.h"
#include "pluginterfaces/vst/ivstcomponent.h"
#include "pluginterfaces/vst/ivsteditcontroller.h"
#include "pluginterfaces/vst/ivstevents.h"
#include "pluginterfaces/vst/ivstprocesscontext.h"
#include "public.sdk/source/common/memorystream.h"
#include "public.sdk/source/vst/hosting/eventlist.h"
#include "public.sdk/source/vst/hosting/hostclasses.h"
#include "public.sdk/source/vst/hosting/module.h"
#include "public.sdk/source/vst/hosting/parameterchanges.h"
#include "public.sdk/source/vst/hosting/processdata.h"
#include "public.sdk/source/vst/utility/stringconvert.h"
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <set>
#include <string>
#include <unistd.h>
#include <vector>
#ifdef _WIN32
#include <windows.h>
#include <psapi.h>
#endif
using namespace Steinberg;
using namespace Steinberg::Vst;
using std::string;

static HostApplication app;
static FILE* report;
static const ParamID HELPERS = 0xb00000;
static const double SR = 48000;

struct Handler : IComponentHandler {
    int restarts = 0;
    tresult PLUGIN_API beginEdit(ParamID) override { return kResultOk; }
    tresult PLUGIN_API performEdit(ParamID, ParamValue) override { return kResultOk; }
    tresult PLUGIN_API endEdit(ParamID) override { return kResultOk; }
    tresult PLUGIN_API restartComponent(int32) override { restarts++; return kResultOk; }
    tresult PLUGIN_API queryInterface(const TUID iid, void** obj) override {
        if (FUnknownPrivate::iidEqual(iid, IComponentHandler::iid) || FUnknownPrivate::iidEqual(iid, FUnknown::iid)) return *obj = this, kResultOk;
        return *obj = nullptr, kNoInterface;
    }
    uint32 PLUGIN_API addRef() override { return 1000; }
    uint32 PLUGIN_API release() override { return 1000; }
};

struct Instance {
    IPtr<IComponent> comp;
    IPtr<IEditController> ctl;
    IPtr<IAudioProcessor> proc;
    Handler handler;
    Instance(VST3::Hosting::Module::Ptr& m, const VST3::Hosting::ClassInfo& c) {
        comp = m->getFactory().createInstance<IComponent>(c.ID());
        if (!comp || comp->initialize(&app) != kResultOk) throw string("cannot create ") + c.name();
        ctl = U::cast<IEditController>(comp), proc = U::cast<IAudioProcessor>(comp);
        if (!ctl || !proc) throw string("not a single component: ") + c.name();
        ctl->setComponentHandler(&handler);
    }
    ~Instance() { ctl->setComponentHandler(nullptr), comp->terminate(); }
    string state() {
        MemoryStream s;
        if (comp->getState(&s) != kResultOk) throw string("getState failed");
        return string(s.getData(), (size_t)s.getSize());
    }
    std::vector<double> knobs() {
        std::vector<double> v;
        for (int32 i = 0; i < ctl->getParameterCount(); ++i) {
            ParameterInfo p{};
            ctl->getParameterInfo(i, p);
            if (p.id < HELPERS) v.push_back(ctl->getParamNormalized(p.id));
        }
        return v;
    }
};

static double db(const std::vector<float>& x) {
    double s = 0;
    for (float v : x) s += (double)v * v;
    return 10 * std::log10(std::max(s / std::max<size_t>(1, x.size()), 1e-20));
}

/// The same text, where numbers may differ in the last digits: a knob is kept as a number from 0 to 1 with seven digits.
static bool alike(const string& a, const string& b) {
    const char *p = a.c_str(), *q = b.c_str();
    while (*p && *q) {
        if ((*p == '-' || isdigit((unsigned char)*p)) && (*q == '-' || isdigit((unsigned char)*q))) {
            char *pe, *qe;
            double x = strtod(p, &pe), y = strtod(q, &qe);
            if (std::fabs(x - y) > 1e-5 * std::max(1., std::max(std::fabs(x), std::fabs(y)))) return false;
            if (pe > p && qe > q) { p = pe, q = qe; continue; }
        }
        if (*p++ != *q++) return false;
    }
    return *p == *q;
}

/// Three seconds: four notes on four channels, or for an effect a plucked tone and clicks. Interleaved stereo.
static std::vector<float> play(Instance& x, bool turn, double* load) {
    const int block = 256;
    ProcessSetup setup{kRealtime, kSample32, block, SR};
    x.proc->setupProcessing(setup);
    for (auto media : {kAudio, kEvent})
        for (auto dir : {kInput, kOutput})
            for (int32 b = 0; b < x.comp->getBusCount(media, dir); ++b) x.comp->activateBus(media, dir, b, true);
    x.comp->setActive(true), x.proc->setProcessing(true);
    HostProcessData d;
    d.prepare(*x.comp, block, kSample32);
    ProcessContext context{};
    context.state = ProcessContext::kTempoValid | ProcessContext::kPlaying | ProcessContext::kProjectTimeMusicValid;
    context.sampleRate = SR, context.tempo = 120;
    ParameterChanges in, out;
    EventList events(64), sent(512);
    d.processMode = kRealtime, d.processContext = &context, d.inputParameterChanges = &in, d.outputParameterChanges = &out;
    d.inputEvents = &events, d.outputEvents = &sent;
    if (turn) {
        // Every knob a little away from where it stands, as a person would leave it.
        for (int32 i = 0; i < x.ctl->getParameterCount(); ++i) {
            ParameterInfo p{};
            x.ctl->getParameterInfo(i, p);
            if (p.id >= HELPERS || p.stepCount) continue;
            double v = x.ctl->getParamNormalized(p.id);
            v = v > 0.5 ? v - 0.07 : v + 0.07;
            int32 k = 0;
            if (auto q = in.addParameterData(p.id, k)) q->addPoint(0, v, k);
            x.ctl->setParamNormalized(p.id, v);
        }
    }
    std::vector<float> take;
    const int keys[] = {48, 60, 64, 67}, total = (int)(3 * SR);
    unsigned seed = 1;
    double spent = 0;
    for (int pos = 0; pos < total; pos += block) {
        for (int n = 0; n < 4; ++n)
            for (bool down : {true, false}) {
                int at = (int)((0.1 + n * 0.15 + (down ? 0 : 1.2)) * SR) - pos;
                if (at < 0 || at >= block) continue;
                Event e{};
                e.sampleOffset = at;
                e.type = down ? Event::kNoteOnEvent : Event::kNoteOffEvent;
                if (down) e.noteOn = {(int16)(n + 1), (int16)keys[n], 0, 0.7f, 0, n + 1};
                else e.noteOff = {(int16)(n + 1), (int16)keys[n], 0.5f, n + 1, 0.f};
                events.addEvent(e);
            }
        for (int32 b = 0; b < d.numInputs; ++b)
            for (int i = 0; i < block; ++i) {
                double t = std::fmod((pos + i) / SR, 0.5), f = 110 * (1 + (pos + i) / (int)(SR / 2) % 4);
                seed = seed * 1664525 + 1013904223;
                double v = 0.3 * std::exp(-6 * t) * (std::fmod(f * t, 1.) * 2 - 1) + 0.2 * std::exp(-200 * t) * ((seed >> 16) / 32768. - 1);
                for (int32 c = 0; c < d.inputs[b].numChannels; ++c) d.inputs[b].channelBuffers32[c][i] = (float)v;
            }
        d.numSamples = block;
        auto t0 = std::chrono::steady_clock::now();
        if (x.proc->process(d) != kResultOk) throw string("process failed");
        spent += std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count();
        context.projectTimeSamples += block, context.projectTimeMusic += block / SR * 2;
        if (d.numOutputs > 0) {
            auto& o = d.outputs[0];
            for (int i = 0; i < block; ++i) take.push_back(o.channelBuffers32[0][i]), take.push_back(o.channelBuffers32[o.numChannels - 1][i]);
        }
        in.clearQueue(), out.clearQueue(), events.clear(), sent.clear();
    }
    x.proc->setProcessing(false), x.comp->setActive(false);
    if (load) *load = spent / (total / SR);
    return take;
}

#ifdef _WIN32
struct Frame : IPlugFrame {
    HWND w = nullptr;
    int resized = 0;
    tresult PLUGIN_API resizeView(IPlugView* v, ViewRect* r) override {
        resized++;
        SetWindowPos(w, nullptr, 0, 0, r->getWidth(), r->getHeight(), SWP_NOMOVE | SWP_NOZORDER);
        return v->onSize(r);
    }
    tresult PLUGIN_API queryInterface(const TUID iid, void** obj) override {
        if (FUnknownPrivate::iidEqual(iid, IPlugFrame::iid) || FUnknownPrivate::iidEqual(iid, FUnknown::iid)) return *obj = this, kResultOk;
        return *obj = nullptr, kNoInterface;
    }
    uint32 PLUGIN_API addRef() override { return 1000; }
    uint32 PLUGIN_API release() override { return 1000; }
};
static void pump(int ms) {
    auto end = GetTickCount64() + ms;
    MSG m;
    while (GetTickCount64() < end) {
        while (PeekMessageW(&m, nullptr, 0, 0, PM_REMOVE)) TranslateMessage(&m), DispatchMessageW(&m);
        Sleep(2);
    }
}
/// What is on the screen where the window is. Returns how many different colours it has.
static size_t photo(HWND w, const string& file) {
    RECT r;
    GetClientRect(w, &r);
    POINT p{0, 0};
    ClientToScreen(w, &p);
    int W = r.right, H = r.bottom;
    HDC screen = GetDC(nullptr), mem = CreateCompatibleDC(screen);
    BITMAPINFO bi{};
    bi.bmiHeader = {sizeof(BITMAPINFOHEADER), W, -H, 1, 32, BI_RGB};
    void* bits = nullptr;
    HBITMAP b = CreateDIBSection(mem, &bi, DIB_RGB_COLORS, &bits, nullptr, 0);
    auto old = SelectObject(mem, b);
    BitBlt(mem, 0, 0, W, H, screen, p.x, p.y, SRCCOPY);
    GdiFlush();
    std::set<unsigned> colours;
    auto* px = (unsigned*)bits;
    for (int i = 0; i < W * H; ++i) colours.insert(px[i] & 0xffffff);
    if (FILE* f = fopen(file.c_str(), "wb")) {
        BITMAPFILEHEADER h{0x4d42, (DWORD)(54 + W * H * 4), 0, 0, 54};
        fwrite(&h, sizeof h, 1, f), fwrite(&bi.bmiHeader, 40, 1, f), fwrite(bits, 4, W * H, f), fclose(f);
    }
    SelectObject(mem, old), DeleteObject(b), DeleteDC(mem), ReleaseDC(nullptr, screen);
    return colours.size();
}
static bool window(Instance& x, const string& name, const string& folder) {
    IPtr<IPlugView> view = owned(x.ctl->createView(ViewType::kEditor));
    if (!view) return fprintf(report, "FAIL %s: no window\n", name.c_str()), false;
    if (view->isPlatformTypeSupported(kPlatformTypeHWND) != kResultTrue) return fprintf(report, "FAIL %s: HWND not supported\n", name.c_str()), false;
    ViewRect r{};
    view->getSize(&r);
    Frame frame;
    frame.w = CreateWindowExW(0, L"probe", L"probe", WS_POPUP | WS_CLIPCHILDREN, 20, 20, std::max(200, (int)r.getWidth()), std::max(100, (int)r.getHeight()), nullptr, nullptr, GetModuleHandleW(nullptr), nullptr);
    ShowWindow(frame.w, SW_SHOW);
    view->setFrame(&frame);
    if (view->attached(frame.w, kPlatformTypeHWND) != kResultOk) return fprintf(report, "FAIL %s: attached refused\n", name.c_str()), false;
    ViewRect s{};
    view->getSize(&s);
    SetWindowPos(frame.w, nullptr, 0, 0, s.getWidth(), s.getHeight(), SWP_NOMOVE | SWP_NOZORDER);
    view->onSize(&s);
    pump(2500);
    size_t colours = photo(frame.w, folder + "/" + name + ".bmp");
    HWND child = GetWindow(frame.w, GW_CHILD);
    view->setFrame(nullptr);
    view->removed();
    pump(100);
    view = nullptr;
    pump(200);
    bool gone = !GetWindow(frame.w, GW_CHILD);
    DestroyWindow(frame.w);
    pump(50);
    bool ok = colours > 50 && child && gone;
    fprintf(report, "%s %s: %d x %d, %zu colours, child window %s, %s after closing\n", ok ? "ok  " : "FAIL", name.c_str(), s.getWidth(), s.getHeight(), colours, child ? "yes" : "NO", gone ? "gone" : "STILL THERE");
    return ok;
}
#endif

int main(int argc, char** argv) {
    report = fdopen(dup(1), "w");
    setvbuf(report, nullptr, _IONBF, 0);
    dup2(2, 1);
    if (argc < 3) return fprintf(report, "usage: see the source\n"), 2;
    string mode = argv[2], folder = argc > 3 ? argv[3] : ".", error;
    if (mode == "load") {
        int n = atoi(argv[3]);
        for (int i = 0; i < n; ++i) {
            auto t0 = std::chrono::steady_clock::now();
            auto m = VST3::Hosting::Module::create(argv[1], error);
            if (!m) return fprintf(report, "cannot load: %s\n", error.c_str()), 1;
            size_t classes = m->getFactory().classInfos().size();
            { Instance x(m, m->getFactory().classInfos()[i % classes]); }
            m = nullptr;
            bool still = false;
            double mb = 0;
#ifdef _WIN32
            still = GetModuleHandleW(L"CommonTone.vst3") != nullptr;
            PROCESS_MEMORY_COUNTERS c{};
            GetProcessMemoryInfo(GetCurrentProcess(), &c, sizeof c), mb = c.PagefileUsage / 1e6;
#endif
            fprintf(report, "%d: %zu classes, %.0f ms, %s, %.0f MB\n", i, classes, 1e3 * std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count(), still ? "STILL LOADED" : "unloaded", mb);
        }
        return 0;
    }
    std::set<string> names(argv + std::min(argc, 4), argv + argc);
    auto module = VST3::Hosting::Module::create(argv[1], error);
    if (!module) return fprintf(report, "cannot load %s: %s\n", argv[1], error.c_str()), 1;
    module->getFactory().setHostContext(&app);
#ifdef _WIN32
    WNDCLASSW wc{};
    wc.lpfnWndProc = DefWindowProcW, wc.hInstance = GetModuleHandleW(nullptr), wc.lpszClassName = L"probe";
    RegisterClassW(&wc);
#endif
    int bad = 0, seen = 0;
    for (auto& c : module->getFactory().classInfos()) {
        if (c.category() != kVstAudioEffectClass || (!names.empty() && !names.count(c.name()))) continue;
        seen++;
        try {
            if (mode == "ids") {
                fprintf(report, "%s ", c.name().c_str());
                for (int i = 0; i < 16; ++i) fprintf(report, "%02X", (unsigned char)c.ID().data()[i]);
                Instance x(module, c);
                int own = 0;
                for (int32 i = 0; i < x.ctl->getParameterCount(); ++i) {
                    ParameterInfo p{};
                    x.ctl->getParameterInfo(i, p), own += p.id < HELPERS;
                }
                fprintf(report, " %s | %s %s | audio in %d out %d, notes in %d out %d | %d knobs of %d | latency %u\n", c.ID().toString().c_str(), c.vendor().c_str(), c.subCategoriesString().c_str(),
                        x.comp->getBusCount(kAudio, kInput), x.comp->getBusCount(kAudio, kOutput), x.comp->getBusCount(kEvent, kInput), x.comp->getBusCount(kEvent, kOutput), own, x.ctl->getParameterCount(), x.proc->getLatencySamples());
            } else if (mode == "play") {
                double load = 0;
                std::vector<float> a, b;
                string saved;
                std::vector<double> knobs;
                {
                    Instance x(module, c);
                    a = play(x, false, &load);
                }
                {
                    Instance x(module, c);
                    play(x, true, nullptr);
                    saved = x.state(), knobs = x.knobs();
                }
                Instance y(module, c), z(module, c);
                std::vector<double> fresh = y.knobs();
                MemoryStream s((void*)saved.data(), (TSize)saved.size());
                bool took = y.comp->setState(&s) == kResultOk;
                // Files from one system must be read on the other.
                if (FILE* f = fopen((folder + "/" + c.name() + ".state").c_str(), "wb")) fwrite(saved.data(), 1, saved.size(), f), fclose(f);
                double off = 0;
                auto back = y.knobs();
                for (size_t i = 0; i < back.size(); ++i) off = std::max(off, std::fabs(back[i] - knobs[i]));
                string again = y.state();
                bool same = alike(again, saved), moved = fresh != knobs, finite = true;
                for (float v : a) finite &= std::isfinite(v);
                if (FILE* f = fopen((folder + "/" + c.name() + ".f32").c_str(), "wb")) fwrite(a.data(), 4, a.size(), f), fclose(f);
                bool ok = took && same && finite && off < 1e-6 && (moved || knobs.empty());
                bad += !ok;
                fprintf(report, "%s %-12s %7.2f dBFS, load %5.2f %%, state %zu bytes: %s, knobs %s, furthest off %.1e%s\n", ok ? "ok  " : "FAIL", c.name().c_str(), db(a), load * 100, saved.size(), took ? again == saved ? "comes back the same" : same ? "comes back, last digits differ" : "DIFFERENT" : "REFUSED",
                        moved ? "had moved" : "HAD NOT MOVED", off, finite ? "" : ", NOT A NUMBER in the sound");
            } else if (mode == "read") {
                // The state that the other system saved.
                Instance y(module, c);
                string saved;
                char buf[4096];
                if (FILE* f = fopen((folder + "/" + c.name() + ".state").c_str(), "rb")) {
                    for (size_t n; (n = fread(buf, 1, sizeof buf, f));) saved.append(buf, n);
                    fclose(f);
                }
                MemoryStream s((void*)saved.data(), (TSize)saved.size());
                bool ok = !saved.empty() && y.comp->setState(&s) == kResultOk && alike(y.state(), saved);
                bad += !ok;
                fprintf(report, "%s %s\n", ok ? "ok  " : "FAIL", c.name().c_str());
            }
#ifdef _WIN32
            else if (mode == "window") {
                Instance x(module, c);
                bad += !window(x, c.name(), folder);
            }
#endif
        } catch (string& e) {
            bad++, fprintf(report, "FAIL %s: %s\n", c.name().c_str(), e.c_str());
        }
    }
    module = nullptr;
    fprintf(report, "%d plugins, %d bad, file unloaded\n", seen, bad);
    return bad || !seen;
}
