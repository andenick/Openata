"""Send the stored components of a Rack tree through the actual Linux VST3."""

import argparse
import gzip
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

from generate import HERE, OUT, ROOT, read, require


def compile_host(path):
    # Same local VST3 SDK and hosting classes as tools/vst3_mpe_host/run.sh.
    host = next(s.split()[1] for s in subprocess.check_output(["rustc", "-vV"],
                text=True).splitlines() if s.startswith("host:"))
    meta = subprocess.check_output(["cargo", "metadata", "--format-version", "1",
                                    "--offline", "--locked", "--filter-platform", host], cwd=ROOT)
    wrapper = next(p for p in json.loads(meta)["packages"] if p["name"] == "clap-wrapper")
    sdk = Path(wrapper["manifest_path"]).parent / "external/vst3sdk"
    source = sdk / "public.sdk/source"
    files = ["vst/hosting/module", "vst/hosting/module_linux", "vst/hosting/hostclasses",
             "vst/hosting/pluginterfacesupport", "vst/utility/stringconvert", "vst/vstinitiids",
             "common/commonstringconvert", "common/memorystream"]
    subprocess.run(["g++", "-std=c++17", "-O1", "-DRELEASE=1", "-I", sdk, "-o", path,
                    HERE / "check_vst3.cpp", *(source / (f + ".cpp") for f in files),
                    *sdk.glob("pluginterfaces/base/*.cpp"), "-ldl", "-lpthread"], check=True)


def components(folder):
    for path in sorted(folder.rglob("*.adg")):
        root = ET.fromstring(gzip.decompress(path.read_bytes()))
        for v in root.findall(".//Vst3Preset"):
            uid = struct.pack(">4i", *(int(read(v, f"Uid/Fields.{i}")) for i in range(4)))
            state = bytes.fromhex(v.findtext("ProcessorState")).decode()
            indices = " ".join(read(m, "Index") + " " + read(m, "ParameterId")
                               for m in v.find("ParameterSettings"))
            yield path, json.loads(state), f"{uid.hex().upper()}\t{state}\t{indices}\n"


def verify(folder, bundle, host, temp):
    files, expected, lines = zip(*components(folder))
    result = subprocess.run([host, bundle.resolve()], input="".join(lines), text=True,
                            env=dict(os.environ, COMMON_TONE_HOME=str(temp)),
                            stdout=subprocess.PIPE, check=True)
    def f32(values):
        return struct.pack(f"{len(values)}f", *values)

    for path, original, received in zip(files, expected, result.stdout.splitlines(), strict=True):
        returned = json.loads(received)
        require(original["plugin"] == returned["plugin"], f"{path} wrong plugin")
        require(original.get("embedded_wav") == returned.get("embedded_wav"), f"{path} changed recording")
        require(f32(original["positions"]) == f32(returned["positions"]),
                f"{path} changed in {original['plugin']}")
    print(f"{len(files)} VST3 components recalled with matching IDs, parameters and positions")


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("bundle", type=Path)
    args.add_argument("--host", type=Path)
    scope = args.add_mutually_exclusive_group()
    scope.add_argument("--folder", type=Path, default=OUT)
    scope.add_argument("--all", action="store_true",
                       help="include kit tracks and a WAV imported via Sample Import (requires Node)")
    opts = args.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        host = opts.host or Path(temp) / "check_vst3"
        if not opts.host:
            compile_host(host)
        verify(opts.folder, opts.bundle, host.resolve(), temp)
        if opts.all:
            verify(ROOT / "Outputs/Openata Kits", opts.bundle, host.resolve(), temp)
            imported = Path(temp) / "import"
            imported.mkdir()
            # Isolate the importer's build module from the Rack project's imports.
            fixture = subprocess.check_output(
                [sys.executable, "-B", "-c", "import test_import, sys; sys.stdout.buffer.write(test_import.rack())"],
                cwd=HERE.parent / "sample_import")
            (imported / "Sampler.adg").write_bytes(fixture)
            verify(imported, opts.bundle, host.resolve(), temp)
