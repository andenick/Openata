"""Starts the robot inside the stand-in for Live, as a program of its own, and talks to it."""
import json
import os
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path[:0] = [ROOT, os.path.join(ROOT, "stand_in")]
sys.dont_write_bytecode = True

import run  # noqa: E402
import toys  # noqa: E402
from session import Session, read_json, write_json  # noqa: E402


class StandIn:
    def __init__(self, rate=16000, library=None, catalogue=None, robot=None, **more):
        self.tmp = tempfile.TemporaryDirectory(prefix="robot ")  # with a space, as on many PCs
        self.dir = self.tmp.name
        self.work, self.library_folder = os.path.join(self.dir, "work"), os.path.join(self.dir, "User Library")
        os.makedirs(self.work)
        os.makedirs(self.library_folder)
        self.catalogue = catalogue or toys.catalogue()
        write_json(os.path.join(self.work, "catalogue.json"), self.catalogue)
        run.install(self.work, self.library_folder, say=lambda t: None)
        self.options = dict(library=library, catalogue=os.path.join(self.work, "catalogue.json"), recordings=os.path.join(self.dir, "Recorded"), rate=rate, robot=os.path.join(self.library_folder, "Remote Scripts", "OpenataTestRobot"), parent=os.getpid(), stop=os.path.join(self.dir, "stop"), trace=os.path.join(self.dir, "trace"), **more)
        self.program = self.log = None
        self.lines, self.sessions = [], []

    def start(self, **faults):
        if faults:
            self.options["faults"] = faults
        path = os.path.join(self.dir, "settings.json")
        write_json(path, self.options)
        if self.log:
            self.log.close()
        self.log = open(os.path.join(self.dir, "log"), "ab")
        self.program = subprocess.Popen([sys.executable, "-B", os.path.join(ROOT, "stand_in", "world.py"), path], stdout=self.log, stderr=subprocess.STDOUT)
        end = time.time() + 30
        while not os.path.isfile(os.path.join(self.work, "connection.json")):
            if self.program.poll() is not None or time.time() > end:
                raise RuntimeError("the stand-in did not start: " + self.output())
            time.sleep(0.02)
        return self

    def session(self, allow="empty", **more):
        s = Session(self.work, None, allow, say=self.lines.append, **more)
        if not self.options["library"]:
            s.lib, s.path = toys.Library(), os.path.join(ROOT, "stand_in", "toys.py")
        else:
            s.path = self.options["library"]
        s.extra.setdefault("wait", 20)
        s.extra["here"] = self.dir
        self.sessions.append(s)
        return s

    def output(self):
        if self.log is None:
            return ""
        self.log.flush()
        with open(os.path.join(self.dir, "log"), encoding="utf-8", errors="replace") as f:
            return f.read()

    def end(self):
        for s in self.sessions:
            s.client.close()
        if self.program and self.program.poll() is None:
            with open(self.options["stop"], "w"):
                pass
            try:
                self.program.wait(15)
            except subprocess.TimeoutExpired:
                self.program.kill()
                self.program.wait()
        out = self.output()
        try:
            with open(self.options["trace"], encoding="utf-8") as f:
                self.trace = set(f.read().split("\n"))
        except OSError:
            self.trace = set()
        if self.log:
            self.log.close()
        self.tmp.cleanup()
        return out

    def __enter__(self):
        return self

    def __exit__(self, *a):
        self.end()
