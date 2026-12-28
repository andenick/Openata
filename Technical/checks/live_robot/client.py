"""Talks to the robot inside Live. One line of JSON each way, on this computer only."""
import csv
import io
import json
import os
import socket
import subprocess
import time


class RobotError(Exception):
    """The robot answered, but with a no. `kind` says why in one or two words."""

    def __init__(self, kind, text, where=""):
        Exception.__init__(self, text)
        self.kind, self.where = kind, where


class LiveGone(Exception):
    """No answer: Live has stopped, hangs, or shows a message that waits for the owner."""


class Client:
    # A plugin that loads for the first time can keep Live busy for a long time without a sign of life.
    SILENCE = 90.0

    def __init__(self, work, allow="nothing"):
        self.work, self.allow, self.sock, self.number, self.rest = work, allow, None, 0, b""
        self.file = os.path.join(work, "connection.json")
        self.started = None

    def connect(self):
        self.close()
        try:
            with open(self.file, encoding="utf-8") as f:
                c = json.load(f)
            s = socket.create_connection(("127.0.0.1", int(c["port"])), timeout=5)
        except (OSError, ValueError, KeyError) as e:
            raise LiveGone("The robot in Live does not answer (%s)." % type(e).__name__)
        self.sock, self.rest, self.started = s, b"", c.get("started")
        try:
            self.do("hello", key=c["key"])
        except LiveGone:
            self.close()
            raise LiveGone("The robot closed the door. Another client may be connected, or the key is old.")
        self.do("allow", what=self.allow)
        return self

    def close(self):
        if self.sock is not None:
            self.sock.close()
        self.sock = None

    def wait(self, seconds, say=print, every=1.0):
        """Waits until the robot is there, for example after Live was started again."""
        if self.sock is not None:
            return self
        end, told = time.time() + seconds, False
        while True:
            try:
                return self.connect()
            except LiveGone:
                if time.time() > end:
                    raise
                if not told and time.time() > end - seconds + 3:
                    say("Waiting for Live. Please start it, answer 'No' if it offers to recover, and open a new Set.")
                    told = True
                time.sleep(every)

    def _line(self, silence):
        while b"\n" not in self.rest:
            self.sock.settimeout(silence)
            try:
                got = self.sock.recv(65536)
            except socket.timeout:
                raise LiveGone("Live has not answered for %d seconds. Look at its window: a message may be open." % silence)
            except OSError:
                got = b""
            if not got:
                raise LiveGone("Live closed the connection.")
            self.rest += got
        line, self.rest = self.rest.split(b"\n", 1)
        return json.loads(line.decode("utf-8"))

    def do(self, name, /, silence=None, **args):
        if self.sock is None:
            raise LiveGone("Not connected.")
        self.number += 1
        try:
            self.sock.sendall(json.dumps({"id": self.number, "do": name, "args": args}).encode("utf-8") + b"\n")
        except OSError:
            self.close()
            raise LiveGone("Live closed the connection.")
        try:
            while True:
                a = self._line(silence or self.SILENCE)
                if a.get("id") != self.number or a.get("busy"):
                    continue
                if a["ok"]:
                    return a["result"]
                raise RobotError(a["error"]["kind"], a["error"]["text"], a["error"].get("where", ""))
        except LiveGone:
            self.close()
            raise


def live_memory_mb():
    """Memory of Live's process in MB, or None where Windows does not tell."""
    if os.name != "nt":
        return None
    try:
        out = subprocess.run(["tasklist", "/fo", "csv", "/nh"], capture_output=True, text=True, timeout=20).stdout
        rows = [r for r in csv.reader(io.StringIO(out)) if len(r) > 4 and r[0].lower().startswith("ableton live") and "index" not in r[0].lower()]
        return max((int("".join(c for c in r[4] if c.isdigit())) // 1024 for r in rows), default=None)
    except (OSError, subprocess.SubprocessError, ValueError):
        return None
