// A small VST3 host that plays our instruments the way a host with MPE does, and measures what comes out.
//
// usage: vst3_mpe_host <bundle.vst3> [--all | --timing | plugin name ...]
//
// See README.md. Every take loads a fresh instance, so two takes differ only in what is played.
#include "pluginterfaces/base/funknownimpl.h"
#include "pluginterfaces/vst/ivstaudioprocessor.h"
#include "pluginterfaces/vst/ivstcomponent.h"
#include "pluginterfaces/vst/ivsteditcontroller.h"
#include "pluginterfaces/vst/ivstevents.h"
#include "pluginterfaces/vst/ivstmidicontrollers.h"
#include "pluginterfaces/vst/ivstnoteexpression.h"
#include "pluginterfaces/vst/ivstprocesscontext.h"
#include "public.sdk/source/common/memorystream.h"
#include "public.sdk/source/vst/hosting/eventlist.h"
#include "public.sdk/source/vst/hosting/hostclasses.h"
#include "public.sdk/source/vst/hosting/module.h"
#include "public.sdk/source/vst/hosting/parameterchanges.h"
#include "public.sdk/source/vst/hosting/processdata.h"
#include "public.sdk/source/vst/utility/stringconvert.h"
#include <algorithm>
#include <cmath>
#include <complex>
#include <cstdarg>
#include <cstdio>
#include <functional>
#include <iterator>
#include <memory>
#include <map>
#include <set>
#include <stdexcept>
#include <string>
#include <unistd.h>
#include <vector>

using namespace Steinberg;
using namespace Steinberg::Vst;
using std::string;
using std::vector;

static const double SR = 48000;
// clap-wrapper numbers its MIDI helper parameters from here. Ours are all below.
static const ParamID HELPERS = 0xb00000;
static HostApplication app;
static FILE* report;

// ---- The host side of one instance ------------------------------------------------------------

/// Counts what the plugin tells the host to change. A finger must never cause any of it.
struct Handler : IComponentHandler {
    int edits = 0;
    tresult PLUGIN_API beginEdit(ParamID) override { return kResultOk; }
    tresult PLUGIN_API performEdit(ParamID id, ParamValue) override { edits += id < HELPERS; return kResultOk; }
    tresult PLUGIN_API endEdit(ParamID) override { return kResultOk; }
    tresult PLUGIN_API restartComponent(int32) override { return kResultOk; }
    tresult PLUGIN_API queryInterface(const TUID iid, void** obj) override {
        if (FUnknownPrivate::iidEqual(iid, IComponentHandler::iid) || FUnknownPrivate::iidEqual(iid, FUnknown::iid)) {
            *obj = static_cast<IComponentHandler*>(this);
            return kResultOk;
        }
        *obj = nullptr;
        return kNoInterface;
    }
    uint32 PLUGIN_API addRef() override { return 1000; }
    uint32 PLUGIN_API release() override { return 1000; }
};

struct Param { ParamID id; string name; int32 flags; bool own; };

/// One thing the player does. `v` is 0..1 as VST3 wants it, except for `tuning`, which is in cents.
struct Act {
    enum Kind { On, Off, Set, Expression, Poly } kind;
    double t;
    int ch = 0, key = 0, id = -1;
    double v = 0;
    ParamID param = 0;       // Set
    NoteExpressionTypeID type = 0; // Expression
    double tuning = 0;       // On
};

struct Take {
    vector<float> l, r;
    string before, after;      // the plugin's saved state: every knob
    vector<double> own0, own1; // every knob as the host sees it
    int edits = 0;             // changes of own parameters the plugin sent to the host
    string moved;              // the first knob that is not where it was
    bool knobs_moved() const { return before != after || own0 != own1 || edits > 0; }
};

struct Plugin {
    VST3::Hosting::Module::Ptr module;
    VST3::Hosting::ClassInfo info;
    vector<std::pair<string, string>> knobs; // set before each take: name, text
    vector<Param> params;
    bool mapping = false;
    int event_inputs = 0;
    std::map<std::pair<int, int>, ParamID> map; // (channel, controller) -> what the plugin answers

    struct Live {
        IPtr<IComponent> comp;
        IPtr<IEditController> ctl;
        IPtr<IAudioProcessor> proc;
        Handler handler;
        ~Live() {
            if (ctl) ctl->setComponentHandler(nullptr);
            if (comp) comp->terminate();
        }
    };
    std::unique_ptr<Live> open() const {
        auto x = std::make_unique<Live>();
        x->comp = module->getFactory().createInstance<IComponent>(info.ID());
        if (!x->comp || x->comp->initialize(&app) != kResultOk) throw std::runtime_error("cannot create " + info.name());
        x->ctl = U::cast<IEditController>(x->comp);
        x->proc = U::cast<IAudioProcessor>(x->comp);
        if (!x->ctl || !x->proc) throw std::runtime_error(info.name() + " is not a single component");
        x->ctl->setComponentHandler(&x->handler);
        return x;
    }
    void look() {
        auto x = open();
        params.clear();
        for (int32 i = 0; i < x->ctl->getParameterCount(); ++i) {
            ParameterInfo p{};
            x->ctl->getParameterInfo(i, p);
            params.push_back({p.id, Vst::StringConvert::convert(p.title), p.flags, p.id < HELPERS});
        }
        event_inputs = x->comp->getBusCount(kEvent, kInput);
        auto m = U::cast<IMidiMapping>(x->ctl);
        mapping = m != nullptr;
        for (int ch = 0; m && ch < 16; ++ch)
            for (int c = 0; c < kCountCtrlNumber; ++c) {
                ParamID id = kNoParamId;
                if (m->getMidiControllerAssignment(0, (int16)ch, (CtrlNumber)c, id) == kResultTrue) map[{ch, c}] = id;
            }
    }
    static string state(IComponent* c) {
        MemoryStream s;
        c->getState(&s);
        return string(s.getData(), (size_t)s.getSize());
    }
    vector<double> own(IEditController* c) const {
        vector<double> v;
        for (auto& p : params)
            if (p.own) v.push_back(c->getParamNormalized(p.id));
        return v;
    }

    Take play(vector<Act> acts, double secs, int block = 256) const {
        std::stable_sort(acts.begin(), acts.end(), [](auto& a, auto& b) { return a.t < b.t; });
        auto x = open();
        ProcessSetup setup{kRealtime, kSample32, block, SR};
        x->proc->setupProcessing(setup);
        for (auto media : {kAudio, kEvent})
            for (auto dir : {kInput, kOutput})
                for (int32 b = 0; b < x->comp->getBusCount(media, dir); ++b) x->comp->activateBus(media, dir, b, true);
        x->comp->setActive(true);
        x->proc->setProcessing(true);

        HostProcessData d;
        d.prepare(*x->comp, block, kSample32);
        ProcessContext context{};
        context.state = ProcessContext::kTempoValid;
        context.sampleRate = SR;
        context.tempo = 120;
        ParameterChanges in, out;
        EventList events(512), sent(512);
        d.processMode = kRealtime;
        d.processContext = &context;
        d.inputParameterChanges = &in;
        d.outputParameterChanges = &out;
        d.inputEvents = &events;
        d.outputEvents = &sent;

        Take take;
        auto run = [&](int n, bool keep) {
            for (int32 b = 0; b < d.numInputs; ++b)
                for (int32 c = 0; c < d.inputs[b].numChannels; ++c) std::fill_n(d.inputs[b].channelBuffers32[c], n, 0.f);
            d.numSamples = n;
            x->proc->process(d);
            context.projectTimeSamples += n;
            for (int32 i = 0; i < out.getParameterCount(); ++i) take.edits += keep && out.getParameterData(i)->getParameterId() < HELPERS;
            if (keep && d.numOutputs > 0) {
                auto& o = d.outputs[0];
                take.l.insert(take.l.end(), o.channelBuffers32[0], o.channelBuffers32[0] + n);
                take.r.insert(take.r.end(), o.channelBuffers32[o.numChannels - 1], o.channelBuffers32[o.numChannels - 1] + n);
            }
            in.clearQueue(), out.clearQueue(), events.clear(), sent.clear();
        };
        auto set = [&](ParamID id, double v, int at) {
            // Like a real host: the sound gets the value with its time, the window gets it as well.
            int32 i = 0;
            if (auto q = in.addParameterData(id, i)) q->addPoint(at, v, i);
            x->ctl->setParamNormalized(id, v);
        };
        for (auto& k : knobs)
            for (auto& p : params)
                if (p.own && p.name == k.first) {
                    ParamValue v = 0;
                    std::u16string text = Vst::StringConvert::convert(k.second);
                    if (x->ctl->getParamValueByString(p.id, (TChar*)text.data(), v) != kResultOk) throw std::runtime_error("bad text for " + k.first);
                    set(p.id, v, 0);
                }
        for (int i = 0; i < 20; ++i) run(block, false);
        take.before = state(x->comp), take.own0 = own(x->ctl), x->handler.edits = 0;

        size_t next = 0;
        long total = (long)(secs * SR);
        for (long pos = 0; pos < total; pos += block) {
            for (; next < acts.size() && acts[next].t * SR < pos + block; ++next) {
                auto& a = acts[next];
                int at = std::max(0L, (long)(a.t * SR) - pos);
                Event e{};
                e.sampleOffset = at;
                switch (a.kind) {
                case Act::Set: set(a.param, a.v, at); continue;
                case Act::On:
                    e.type = Event::kNoteOnEvent;
                    e.noteOn = {(int16)a.ch, (int16)a.key, (float)a.tuning, (float)a.v, 0, a.id};
                    break;
                case Act::Off:
                    e.type = Event::kNoteOffEvent;
                    e.noteOff = {(int16)a.ch, (int16)a.key, 0.5f, a.id, 0.f};
                    break;
                case Act::Poly:
                    e.type = Event::kPolyPressureEvent;
                    e.polyPressure = {(int16)a.ch, (int16)a.key, (float)a.v, a.id};
                    break;
                case Act::Expression:
                    e.type = Event::kNoteExpressionValueEvent;
                    e.noteExpressionValue = {a.type, a.id, a.v};
                }
                events.addEvent(e);
            }
            run(block, true);
        }
        take.after = state(x->comp), take.own1 = own(x->ctl), take.edits += x->handler.edits;
        for (size_t i = 0, k = 0; i < params.size() && take.moved.empty(); ++i)
            if (params[i].own && take.own0[k] != take.own1[k++]) {
                char s[160];
                snprintf(s, sizeof s, "MOVED (%s, %.3f to %.3f)", params[i].name.c_str(), take.own0[k - 1], take.own1[k - 1]);
                take.moved = s;
            }
        x->proc->setProcessing(false);
        x->comp->setActive(false);
        return take;
    }
};

// ---- What a player does -----------------------------------------------------------------------

static Act on(double t, int ch, int key, int id = -1, double tuning = 0) { return {Act::On, t, ch, key, id, 0.4, 0, 0, tuning}; }
static Act off(double t, int ch, int key, int id = -1) { return {Act::Off, t, ch, key, id}; }
static Act set(double t, ParamID p, double v) { return {Act::Set, t, 0, 0, -1, v, p}; }
static Act expression(double t, NoteExpressionTypeID type, int id, double v) { return {Act::Expression, t, 0, 0, id, v, 0, type}; }
static Act poly(double t, int ch, int key, int id, double v) { return {Act::Poly, t, ch, key, id, v}; }

/// Pitch bend as a parameter value, by way of MIDI's 14 bits.
static double bend(double semis, double range) { return std::clamp(8192 + std::round(semis / range * 8192), 0., 16383.) / 16383; }
static double tuning(double semis) { return 0.5 + semis / 240; }

/// A finger that moves from one place to another in a fifth of a second.
static vector<Act> glide(double from, double to, const std::function<Act(double, double)>& f, double t = 0.4) {
    vector<Act> v;
    for (int k = 0; k <= 20; ++k) v.push_back(f(t + k * 0.01, from + (to - from) * k / 20));
    return v;
}
static vector<Act> operator+(vector<Act> a, const vector<Act>& b) { return a.insert(a.end(), b.begin(), b.end()), a; }

// ---- Measuring --------------------------------------------------------------------------------

/// Strength of one frequency in part of a take, with a Hann window.
static double strength(const Take& x, double hz, double t0, double t1) {
    size_t a = (size_t)(t0 * SR), n = std::min((size_t)(t1 * SR), x.l.size()) - a;
    std::complex<double> sum = 0, z = 1, w = std::polar(1., -2 * M_PI * hz / SR), h = 1, hw = std::polar(1., 2 * M_PI / n);
    for (size_t i = 0; i < n; ++i, z *= w, h *= hw) sum += z * (0.5 - 0.5 * h.real()) * (double)(x.l[a + i] + x.r[a + i]);
    return std::abs(sum) / n * 2;
}
static double cents(double a, double b) { return 1200 * std::log2(a / b); }
/// The strongest frequency between two others.
static double pitch(const Take& x, double lo, double hi, double t0, double t1) {
    double best = lo, top = -1, step = std::pow(2, 3. / 1200);
    for (double f = lo; f <= hi; f *= step)
        if (double s = strength(x, f, t0, t1); s > top) top = s, best = f;
    double a = best / step, b = best * step, g = 0.6180339887;
    double c = b - g * (b - a), d = a + g * (b - a), fc = strength(x, c, t0, t1), fd = strength(x, d, t0, t1);
    while (cents(b, a) > 0.002) {
        if (fc > fd) b = d, d = c, fd = fc, c = b - g * (b - a), fc = strength(x, c, t0, t1);
        else a = c, c = d, fc = fd, d = a + g * (b - a), fd = strength(x, d, t0, t1);
    }
    return (a + b) / 2;
}
static double hz(double key) { return 440 * std::pow(2, (key - 69) / 12); }
/// Largest change in dB of any audible partial of a note between two takes, leaving out partials that the
/// other note, or an octave below it, also has. Oscillators are detuned, so near is within a quarter of a semitone.
static double change(const Take& a, const Take& b, double f0, double other, double t0, double t1) {
    vector<double> u, v;
    for (int k = 1; k <= 12; ++k) {
        double f = k * f0, beside = std::fabs(f - std::round(f / other * 2) * other / 2);
        if (beside > std::max(10., 0.0145 * f)) u.push_back(strength(a, f, t0, t1)), v.push_back(strength(b, f, t0, t1));
    }
    double top = std::max(*std::max_element(u.begin(), u.end()), *std::max_element(v.begin(), v.end())), most = 0;
    for (size_t k = 0; k < u.size(); ++k)
        if (std::max(u[k], v[k]) > top * 3e-3) most = std::max(most, std::fabs(20 * std::log10(std::max(v[k], 1e-9) / std::max(u[k], 1e-9))));
    return most;
}
static double loudness(const vector<float>& x) {
    double s = 0;
    for (float v : x) s += v * v;
    return std::sqrt(s / std::max<size_t>(x.size(), 1));
}
/// Difference between two takes against the first one, in dB. -999 means every sample is the same.
static double difference(const Take& a, const Take& b) {
    vector<float> d(a.l.size() * 2);
    for (size_t i = 0; i < a.l.size(); ++i) d[2 * i] = a.l[i] - b.l[i], d[2 * i + 1] = a.r[i] - b.r[i];
    double x = loudness(d), y = std::hypot(loudness(a.l), loudness(a.r));
    return x == 0 ? -999 : 20 * std::log10(x / std::max(y, 1e-12));
}

// ---- Report -----------------------------------------------------------------------------------

static int failed = 0, passed = 0;
static void check(bool ok, const char* format, ...) {
    va_list a;
    va_start(a, format);
    fprintf(report, "  %s  ", ok ? "pass" : "FAIL"), vfprintf(report, format, a), fprintf(report, "\n");
    va_end(a);
    (ok ? passed : failed)++;
}
/// A fault of clap-wrapper that this repository cannot mend. Shown, not counted.
static void limit(bool ok, const char* format, ...) {
    va_list a;
    va_start(a, format);
    fprintf(report, "  %s  ", ok ? "pass" : "wrap"), vfprintf(report, format, a), fprintf(report, "\n");
    va_end(a);
}
static const char* moved(const Take& t) { return !t.knobs_moved() ? "still" : t.moved.empty() ? "MOVED" : t.moved.c_str(); }

// ---- Tests ------------------------------------------------------------------------------------

/// 5. What the host's parameter list looks like.
static void parameters(const Plugin& p) {
    int own = 0, helpers = 0, automatable = 0, hidden = 0, readonly = 0, program = 0, own_automatable = 0;
    for (auto& x : p.params) {
        own += x.own, own_automatable += x.own && (x.flags & ParameterInfo::kCanAutomate);
        if (x.own) continue;
        helpers++, automatable += !!(x.flags & ParameterInfo::kCanAutomate), hidden += !!(x.flags & ParameterInfo::kIsHidden);
        readonly += !!(x.flags & ParameterInfo::kIsReadOnly), program += !!(x.flags & ParameterInfo::kIsProgramChange);
    }
    fprintf(report, "  info  %zu parameters: %d own (%d automatable) + %d helpers (%d automatable, %d hidden, %d read-only, %d program change)\n", p.params.size(), own,
           own_automatable, helpers, automatable, hidden, readonly, program);
    fprintf(report, "  info  automatable in all: %d%s\n", own_automatable + automatable, own_automatable + automatable > 64 ? ", MORE THAN 64" : "");
}

/// 1. Every channel must lead to a helper parameter of its own.
static bool mapping(const Plugin& p) {
    std::set<ParamID> known, seen;
    for (auto& x : p.params) known.insert(x.id);
    int answers = 0, missing = 0, ours = 0, twice = 0;
    for (int ch = 0; ch < 16; ++ch)
        for (int c : {(int)kAfterTouch, (int)kPitchBend, 74}) {
            auto a = p.map.find({ch, c});
            if (a == p.map.end()) continue;
            answers++, missing += !known.count(a->second), ours += a->second < HELPERS, twice += !seen.insert(a->second).second;
        }
    bool ok = answers == 48 && !missing && !ours && !twice;
    check(ok, "1  mapping, 16 channels x aftertouch, bend, CC 74: %d of 48 answered, %d unknown, %d are our own knobs, %d repeated", answers, missing, ours, twice);
    return ok;
}

static const int A = 60, B = 71; // no partial of one meets a partial of the other
static const double T0 = 0.7, T1 = 1.7, LONG = 1.75;

/// Two notes; the first is bent. Both pitches against the take without a bend.
static void bent(const char* what, const Take& plain, const Take& t, double semis, double semis_b = 0) {
    auto range = [](const Take& x, int key, double s) { return pitch(x, hz(key + std::min(0., s) - 0.45), hz(key + std::max(0., s) + 0.45), T0, T1); };
    double b0 = range(plain, B, 0), b1 = range(t, B, semis_b);
    double a = cents(range(t, A, semis), range(plain, A, 0)), b = cents(b1, b0);
    // If the other note went somewhere else, little is left where it should be.
    double left = 20 * std::log10(strength(t, b1, T0, T1) / strength(plain, b0, T0, T1));
    bool gone = left < -12;
    check(std::fabs(a - 100 * semis) < 5 && std::fabs(b - 100 * semis_b) < 1 && !gone && !t.knobs_moved(),
          "%s: bent note %+.2f ct (target %+.0f), other note %+.2f ct (target %+.0f)%s, knobs %s", what, a, 100 * semis, b, 100 * semis_b,
          gone ? " AND IS NO LONGER THERE" : "", moved(t));
}
/// Two notes; something is done to the first. Its partials must change, the other's must not.
static void shaped(const char* what, const Take& plain, const Take& t) {
    double a = change(plain, t, hz(A), hz(B), T0, T1), b = change(plain, t, hz(B), hz(A), T0, T1);
    check(a > 1 && b < 0.1 && !t.knobs_moved(), "%s: this note changes by %.1f dB, the other by %.3f dB, knobs %s", what, a, b, moved(t));
}

static void full(Plugin& p) {
    mapping(p);
    auto at = [&](int ch, int c) { auto x = p.map.find({ch, c}); return x == p.map.end() ? kNoParamId : x->second; };
    auto finger = [&](int ch, int c, double from, double to) { return glide(from, to, [&, ch, c](double t, double v) { return set(t, at(ch, c), v); }); };
    // Channel numbers here count from 0, so 1 and 2 are the first two note channels of MPE.
    vector<Act> chord = {on(0.05, 1, A, 1), on(0.05, 2, B, 2)};
    Take plain = p.play(chord, LONG);

    bent("2  bend by parameter, 48 semitones", plain, p.play(chord + finger(1, kPitchBend, bend(0, 48), bend(3, 48)), LONG), 3);
    bent("2  the same downwards", plain, p.play(chord + finger(1, kPitchBend, bend(0, 48), bend(-3, 48)), LONG), -3);
    bent("2  bent before the note starts", plain, p.play(chord + vector<Act>{set(0.02, at(1, kPitchBend), bend(3, 48))}, LONG), 3);
    {
        vector<Act> first = {on(0.05, 0, A, 1), on(0.05, 1, B, 2)};
        bent("2  first channel, 2 semitones, for all", p.play(first, LONG), p.play(first + finger(0, kPitchBend, bend(0, 2), bend(1, 2)), LONG), 1, 1);
    }
    shaped("3  slide by parameter", plain, p.play(chord + finger(1, 74, 0, 1), LONG));
    shaped("3  pressure by parameter", plain, p.play(chord + finger(1, kAfterTouch, 0, 1), LONG));
    {
        vector<Act> alone = {on(0.05, 2, B, 2)}, near = finger(1, kPitchBend, bend(0, 48), bend(12, 48)) + finger(1, 74, 0, 1) + finger(1, kAfterTouch, 0, 1);
        Take a = p.play(alone, LONG), again = p.play(alone, LONG), b = p.play(alone + near, LONG);
        double same = difference(a, again), d = difference(a, b);
        check(d <= std::max(same, -120.) && !b.knobs_moved(), "3  a note alone while all three move on the next channel: %s, knobs %s",
              d == -999 ? "every sample the same" : "it changed", moved(b));
    }
    auto by_note = [&](NoteExpressionTypeID type, double from, double to) { return glide(from, to, [=](double t, double v) { return expression(t, type, 1, v); }); };
    auto by_poly = [&](int id) { return glide(0, 1, [=](double t, double v) { return poly(t, 1, A, id, v); }); };
    bent("4  note expression, tuning", plain, p.play(chord + by_note(kTuningTypeID, tuning(0), tuning(3)), LONG), 3);
    bent("4  tuning in the note-on, 50 cents", plain, p.play({on(0.05, 1, A, 1, 50), on(0.05, 2, B, 2)}, LONG), 0.5);
    shaped("4  note expression, brightness", plain, p.play(chord + by_note(kBrightnessTypeID, 0, 1), LONG));
    shaped("4  poly pressure", plain, p.play(chord + by_poly(1), LONG));
    {
        // Many hosts number notes by free slot. Id 1 belonged to an earlier note on the key that note 2 now holds.
        vector<Act> slots = {on(0.0, 1, B, 1), off(0.04, 1, B, 1), on(0.05, 1, A, 1), on(0.05, 2, B, 2)};
        bent("4  a note id used a second time", p.play(slots, LONG), p.play(slots + by_note(kTuningTypeID, tuning(0), tuning(3)), LONG), 3);
    }
    {
        // Pads send a last pressure of zero when the finger has already left.
        vector<Act> left = {on(0.05, 1, A, 1), off(0.2, 1, A, 1), on(0.05, 2, B, 2)};
        Take a = p.play(left, LONG), b = p.play(left + by_poly(1), LONG);
        check(difference(a, b) <= std::max(difference(a, p.play(left, LONG)), -120.) && !b.knobs_moved(),
              "4  poly pressure after its note ended: %s, knobs %s", difference(a, b) == -999 ? "every sample the same" : "it changed", moved(b));
    }
    {
        vector<Act> bare = {on(0.05, 1, A), on(0.05, 2, B)};
        Take a = p.play(bare, LONG), b = p.play(bare + by_poly(-1), LONG);
        double x = change(a, b, hz(A), hz(B), T0, T1), y = change(a, b, hz(B), hz(A), T0, T1);
        limit(x > 1 && y < 0.1, "4  poly pressure from a host without note ids: pressed note changes by %.1f dB, the other by %.1f dB", x, y);
    }
    {
        Take b = p.play(chord + vector<Act>{set(0.02, at(1, kPitchBend), 0.5)}, LONG);
        double a = cents(pitch(b, hz(A - 0.45), hz(A + 0.45), T0, T1), pitch(plain, hz(A - 0.45), hz(A + 0.45), T0, T1));
        limit(std::fabs(a) < 0.1, "2  bend parameter at exactly 0.5: %+.2f ct from the middle", a);
    }
    {
        // The channel is still bent from its last note. The new one starts straight, and moves again in the same block.
        const int block = 2048;
        double t = 24 * block / SR, end = t + 1950 / SR;
        ParamID b = at(1, kPitchBend);
        vector<Act> v = {set(0.1, b, bend(3, 48)), set(t, b, bend(0, 48)), on(t, 1, A, 1), set(end, b, bend(0, 48))};
        Take x = p.play(v, 1.2, block), y = p.play({on(t, 1, A, 1)}, 1.2, block);
        double d = cents(pitch(x, hz(A - 0.5), hz(A + 3.5), t, end), pitch(y, hz(A - 0.5), hz(A + 3.5), t, end));
        limit(std::fabs(d) < 20, "2  two bends in one block of %d: the first 40 ms are %+.0f ct off", block, d);
    }
}

/// For every plugin: the list, and for instruments whether each gesture is heard on its own channel only.
static void quick(Plugin& p, const string& name) {
    if (p.event_inputs == 0) {
        int helpers = (int)std::count_if(p.params.begin(), p.params.end(), [](auto& x) { return !x.own; });
        check(!p.mapping && helpers == 0, "effect: no note input, %s MIDI mapping, %d helper parameters", p.mapping ? "but a" : "no", helpers);
        return;
    }
    if (!mapping(p)) return;
    int key = 0;
    Take plain;
    // Place opens the closed hat. MIDI 60 is outside the kit's mapped drum pads.
    for (int k : {name == "Openata Drum Kit" ? 42 : 60, 48, 36}) {
        plain = p.play({on(0.05, 1, key = k, 1)}, 1);
        if (loudness(plain.l) > 1e-4) break;
    }
    bool sounds = loudness(plain.l) > 1e-4;
    double noise = sounds ? difference(plain, p.play({on(0.05, 1, key, 1)}, 1)) : 0;
    string heard;
    bool still = !plain.knobs_moved(), apart = true;
    // The finger moves while the key goes down, because a drum may be over a tenth of a second later.
    struct { const char* name; int c; double from, to; } gestures[] = {{"bend", kPitchBend, bend(0, 48), bend(3, 48)}, {"slide", 74, 0, 1}, {"pressure", kAfterTouch, 0, 1}};
    for (auto& g : gestures)
        for (int ch : {1, 2}) {
            ParamID id = p.map[{ch, g.c}];
            Take t = p.play(vector<Act>{on(0.05, 1, key, 1)} + glide(g.from, g.to, [&](double s, double v) { return set(s, id, v); }, 0), 1);
            still &= !t.knobs_moved();
            if (!sounds) continue;
            double d = difference(plain, t);
            if (ch == 1) {
                char s[64];
                snprintf(s, sizeof s, " %s %s", g.name, d > std::max(noise + 10, -60.) ? "yes" : "no");
                heard += s;
            } else apart &= d <= std::max(noise + 1, -120.);
        }
    const bool expected = name.rfind("Openata ", 0) == 0;
    const bool responds = sounds && heard.find(" no") == string::npos && !heard.empty();
    check(still && apart && (!expected || responds), "key %d, heard:%s; on another channel: %s; knobs %s%s", key, sounds ? heard.c_str() : " (makes no sound itself)", apart ? "nothing" : "SOMETHING",
          still ? "still" : "MOVED", noise > -999 && sounds ? " (not the same twice)" : "");
}

/// 6. Null stands for a channel that nobody uses, and a bus can be missing. A plugin that goes to such an
/// address takes the host down with it: then this program ends here, without its last line.
static void holes(const Plugin& p) {
    const int n = 256;
    /// Two bits for each bus, the output last: is there a left and a right channel? Of the inputs only the
    /// first `given` are handed over. Gives the loudness, or -1 if old memory is left in an output.
    auto run = [&](unsigned open, int given, bool output = true) {
        auto x = p.open();
        ProcessSetup setup{kRealtime, kSample32, n, SR};
        x->proc->setupProcessing(setup);
        const int ins = x->comp->getBusCount(kAudio, kInput);
        for (int32 b = 0; b < given; ++b) x->comp->activateBus(kAudio, kInput, b, open >> 2 * b & 3);
        x->comp->activateBus(kAudio, kOutput, 0, true);
        x->comp->setActive(true);
        x->proc->setProcessing(true);
        double sum = 0;
        for (int block = 0; block < 12; ++block) {
            vector<float> in(n), out[2] = {vector<float>(n, 9.f), vector<float>(n, 9.f)};
            for (int i = 0; i < n; ++i) in[i] = 0.3f * (float)std::sin((block * n + i) * 0.05);
            vector<float*> to(2 * ins + 2);
            for (int c = 0; c < 2 * ins + 2; ++c) to[c] = open >> c & 1 ? (c < 2 * ins ? in.data() : out[c & 1].data()) : nullptr;
            vector<AudioBusBuffers> bus(ins + 1);
            for (int b = 0; b <= ins; ++b) bus[b].numChannels = 2, bus[b].channelBuffers32 = &to[2 * b];
            ProcessData d;
            d.processMode = kRealtime, d.symbolicSampleSize = kSample32, d.numSamples = n;
            d.numInputs = given, d.inputs = given ? bus.data() : nullptr;
            d.numOutputs = output, d.outputs = output ? &bus[ins] : nullptr;
            x->proc->process(d);
            for (int c = 0; c < 2 && output; ++c)
                for (float y : out[c]) {
                    if (to[2 * ins + c] && y == 9.f) sum = NAN;
                    if (to[2 * ins + c]) sum += y * y;
                }
        }
        x->proc->setProcessing(false);
        x->comp->setActive(false);
        return std::isnan(sum) ? -1 : std::sqrt(sum);
    };
    const int ins = p.open()->comp->getBusCount(kAudio, kInput);
    const unsigned all = (4u << 2 * ins) - 1;
    bool written = true;
    for (unsigned open = 0; open <= all; ++open) written &= run(open, ins) >= 0;
    check(written, "6  null for channels nobody uses, %u mixtures: no crash, %s", all + 1, written ? "all others written" : "OLD MEMORY IN AN OUTPUT");
    if (ins == 0) return;
    double none = run(all, 0), without = run(all, ins - 1), closed = run(all & ~(3u << 2 * (ins - 1)), ins);
    run(all, ins, false);
    bool same = ins == 1 || without > closed / 2;
    limit(none >= 0 && without >= 0 && same, "6  missing buses: %s%s", none < 0 || without < 0 ? "OLD MEMORY IN AN OUTPUT" : "outputs written",
          ins == 1 ? "" : same ? ", plays on without its sidechain" : ", SILENT without its sidechain");
}

// VST3 supplies transport once per process call. Make the 120 -> 150 BPM
// change on a deliberately short block boundary, 307 frames after a second.
// Only projectTimeMusic is a beat cursor. The bar start may stay unchanged for
// thousands of samples, and the tempo flag may be missing between changes.
enum class Timing { Full, ProjectOnly, BarOnly };
static vector<float> tremolo(const Plugin& p, int rate, Timing timing) {
    auto x = p.open();
    // Eighth-note swing in Tremolo, index 9 of the 0..21 Length range.
    string json = R"({"plugin":"volume-shaper","params":{"mode":1,"shape":0.5,)"
                  R"("length":0.42857142857142855,"depth":1,"pan":-1,"offset":0,"output":0}})";
    MemoryStream stream(json.data(), json.size());
    ProcessSetup setup{kRealtime, kSample32, 1024, double(rate)};
    if (x->comp->setState(&stream) != kResultOk || x->proc->setupProcessing(setup) != kResultOk)
        throw std::runtime_error("cannot set up Volume Shaper");
    for (auto dir : {kInput, kOutput})
        for (int32 b = 0; b < x->comp->getBusCount(kAudio, dir); ++b)
            x->comp->activateBus(kAudio, dir, b, true);
    if (x->comp->setActive(true) != kResultOk || x->proc->setProcessing(true) != kResultOk)
        throw std::runtime_error("cannot start Volume Shaper");
    HostProcessData d;
    d.prepare(*x->comp, setup.maxSamplesPerBlock, kSample32);
    ProcessContext t{};
    d.processMode = kRealtime;
    d.processContext = &t;
    t.sampleRate = rate;
    t.timeSigNumerator = 4;
    t.timeSigDenominator = 4;
    const int change = rate + 307;
    vector<float> audio(2 * rate);
    constexpr int sizes[] = {37, 256, 511, 64, 1024, 1, 128};
    for (int at = 0, k = 0; at < 2 * rate; ++k) {
        const int n = std::min(sizes[k % std::size(sizes)], (at < change ? change : 2 * rate) - at);
        const double beat = 2.0 * at / rate + 0.5 * std::max(0, at - change) / rate;
        t.state = ProcessContext::kPlaying | ProcessContext::kTimeSigValid;
        if (timing != Timing::ProjectOnly) t.state |= ProcessContext::kBarPositionValid;
        if (timing != Timing::BarOnly) t.state |= ProcessContext::kProjectTimeMusicValid;
        if (timing != Timing::BarOnly || at == 0 || at == change) t.state |= ProcessContext::kTempoValid;
        t.projectTimeSamples = at;
        t.tempo = at < change ? 120 : 150;
        // ProjectOnly seeks half a swing, testing that a supplied musical
        // position takes precedence over seconds even without a bar flag.
        t.projectTimeMusic = beat + (timing == Timing::ProjectOnly && at >= change ? 0.25 : 0);
        t.barPositionMusic = 4 * std::floor(beat / 4);
        d.numSamples = n;
        for (int32 b = 0; b < d.numInputs; ++b)
            for (int32 c = 0; c < d.inputs[b].numChannels; ++c)
                std::fill_n(d.inputs[b].channelBuffers32[c], n, b == 0 ? 0.25f : 0.f);
        auto out = d.outputs[0].channelBuffers32;
        std::fill_n(out[0], n, NAN);
        if (x->proc->process(d) != kResultOk) throw std::runtime_error("Volume Shaper process failed");
        std::copy_n(out[0], n, audio.data() + at);
        at += n;
    }
    x->proc->setProcessing(false);
    x->comp->setActive(false);
    return audio;
}

static void timing_checks(const Plugin& p) {
    for (int rate : {44100, 48000, 96000}) {
        const int change = rate + 307;
        auto full = tremolo(p, rate, Timing::Full);
        auto seek = tremolo(p, rate, Timing::ProjectOnly);
        auto bars = tremolo(p, rate, Timing::BarOnly);
        // Measure one period from each rising threshold crossing to the next.
        int last = 0, before = 0, after = 0;
        bool periods = true, finite = true;
        float error = 0;
        for (int i = rate / 10; i < 2 * rate; ++i) {
            finite &= std::isfinite(full[i]) && std::isfinite(seek[i]) && std::isfinite(bars[i]);
            error = std::max(error, std::abs(full[i] - bars[i]));
            if (full[i - 1] < 0.125f && full[i] >= 0.125f) {
                if (last && (i < change || last >= change)) {
                    const int bpm = i < change ? 120 : 150;
                    periods &= std::abs(i - last - rate * 30.0 / bpm) <= 2;
                    if (i < change) ++before;
                    else ++after;
                }
                last = i;
            }
        }
        check(finite && periods && before >= 2 && after >= 2,
              "%d Hz, eighth notes follow 120 then 150 BPM, blocks of 1 to 1024 frames", rate);
        check(seek[change - 1] > 0.18f && seek[change + 512] < 0.05f && full[change + 512] > 0.18f,
              "%d Hz, project beat seek without bar position", rate);
        check(finite && error < 1e-5f, "%d Hz, bar start without project beat, peak difference %.7f", rate, error);
    }
}

int main(int argc, char** argv) {
    // The wrapper prints notes of its own to the standard output. They go where its errors go.
    report = fdopen(dup(1), "w");
    setvbuf(report, nullptr, _IOLBF, 0);
    dup2(2, 1);
    if (argc < 2) return fprintf(report, "usage: %s <bundle.vst3> [--all | --timing | plugin name ...]\n", argv[0]), 2;
    string error;
    auto module = VST3::Hosting::Module::create(argv[1], error);
    if (!module) return fprintf(report, "cannot load %s: %s\n", argv[1], error.c_str()), 2;
    module->getFactory().setHostContext(&app);
    bool all = false;
    const bool timing = argc == 3 && string(argv[2]) == "--timing";
    std::set<string> names;
    for (int i = 2; i < argc; ++i) string(argv[i]) == "--all" ? (void)(all = true) : (void)names.insert(argv[i]);
    if (!all && names.empty()) names = {"Loom", "Vesper", "Tine", "Keel"};
    if (timing) names = {"Openata Volume Shaper"};

    // Knobs that must stand elsewhere. Loom's slide turns a warp that is off. All of Tine's notes go through one
    // amplifier, so a louder note presses down the others, as in a real one: with less drive this can be told
    // from a gesture that reaches the wrong note.
    const std::map<string, vector<std::pair<string, string>>> knobs = {{"Loom", {{"Slide to", "Position"}}}, {"Tine", {{"Drive", "0"}}}};
    int found = 0;
    try {
        for (auto& c : module->getFactory().classInfos()) {
            if (c.category() != kVstAudioEffectClass || (!all && !names.count(c.name()))) continue;
            Plugin p{module, c};
            if (auto k = knobs.find(c.name()); k != knobs.end() && !all) p.knobs = k->second;
            p.look();
            found++;
            fprintf(report, "%s\n", c.name().c_str());
            if (timing) {
                timing_checks(p);
                continue;
            }
            parameters(p);
            all || p.event_inputs == 0 ? quick(p, c.name()) : full(p);
            holes(p);
        }
    } catch (std::exception& e) {
        return fprintf(report, "%s\n", e.what()), 2;
    }
    fprintf(report, "%d plugins, %d checks passed, %d failed\n", found, passed, failed);
    return failed || !found;
}
