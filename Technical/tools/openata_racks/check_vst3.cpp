// Linux smoke test for the real plug-in, independent of the registry used to write Racks.
#include "pluginterfaces/base/funknownimpl.h"
#include "pluginterfaces/vst/ivstcomponent.h"
#include "pluginterfaces/vst/ivsteditcontroller.h"
#include "public.sdk/source/common/memorystream.h"
#include "public.sdk/source/vst/hosting/hostclasses.h"
#include "public.sdk/source/vst/hosting/module.h"
#include <algorithm>
#include <cstdio>
#include <iostream>
#include <sstream>
#include <string>
#include <unistd.h>

using namespace Steinberg;
using namespace Steinberg::Vst;

int main(int argc, char** argv) {
    if (argc != 2) return 2;
    auto output = fdopen(dup(1), "w");
    dup2(2, 1); // Keep wrapper diagnostics clear of the returned states.
    HostApplication app;
    std::string error;
    auto module = VST3::Hosting::Module::create(argv[1], error);
    if (!module) return std::cerr << error << '\n', 1;
    module->getFactory().setHostContext(&app);
    auto classes = module->getFactory().classInfos();
    std::string line;
    while (std::getline(std::cin, line)) {
        std::istringstream request(line);
        std::string uid, state;
        std::getline(request, uid, '\t');
        std::getline(request, state, '\t');
        auto info = std::find_if(classes.begin(), classes.end(), [&](auto& c) {
            return c.ID().toString(false) == uid;
        });
        if (info == classes.end()) return std::cerr << "Unknown VST3 " << uid << '\n', 1;
        auto comp = module->getFactory().createInstance<IComponent>(info->ID());
        if (!comp || comp->initialize(&app) != kResultOk) return 1;
        auto controller = U::cast<IEditController>(comp);
        if (!controller) return 1;
        MemoryStream input(state.data(), state.size()), saved;
        if (comp->setState(&input) != kResultOk || comp->getState(&saved) != kResultOk)
            return std::cerr << info->name() << " failed to recall its state\n", 1;
        int32 slot;
        ParamID id;
        while (request >> slot >> id) {
            ParameterInfo p{};
            if (controller->getParameterInfo(slot, p) != kResultOk || p.id != id) {
                std::cerr << info->name() << " parameter " << slot << " has ID " << p.id
                          << ", expected " << id << '\n';
                return 1;
            }
        }
        fwrite(saved.getData(), 1, saved.getSize(), output);
        fputc('\n', output);
        comp->terminate();
    }
    return fclose(output) != 0;
}
