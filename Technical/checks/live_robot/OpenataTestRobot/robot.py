"""The part that Live talks to: a clock, a door for one client, and one command at a time.

Everything runs in Live's own main thread, called by Live's timer. There are no other threads,
because Live's objects may only be touched from there. No call here waits: sockets never block, and
long commands are cut into slices (generators), so that Live's window stays alive.
"""
import json
import os
import socket
import time
import traceback

import Live

from .commands import MORE, Commands, Refusal

VERSION = "1"
PORTS = range(41912, 41922)
SLICE = 0.012  # seconds of work in one call of the clock
LONGEST_LINE = 4 * 1024 * 1024
WRONG_KEYS = 10


def _same(a, b):
    """Compares two keys in a time that does not tell where they differ."""
    a, b = a.encode("utf-8"), b.encode("utf-8")
    d = len(a) ^ len(b)
    for i in range(max(len(a), len(b))):
        d |= (a[i] if i < len(a) else 0) ^ (b[i] if i < len(b) else 1)
    return d == 0


def work_folder():
    """Where key and results go. The installer writes the place into work_folder.txt."""
    here = os.path.dirname(os.path.abspath(__file__))
    try:
        with open(os.path.join(here, "work_folder.txt"), encoding="utf-8") as f:
            place = f.read().strip()
        if place and os.path.isdir(place):
            return place
    except OSError:
        pass
    return here


class Robot(object):
    def __init__(self, c_instance):
        self._c = c_instance
        self._door = self._client = self._job = self._timer = None
        self._in, self._out, self._known, self._since, self._wrong = b"", b"", False, 0.0, 0
        self._inside = self._closed = False
        self._beat = 0.0
        self._file = os.path.join(work_folder(), "connection.json")
        self.commands = Commands(c_instance, Live, self.log)
        try:
            self._open()
        except Exception:
            self.log("cannot start: " + traceback.format_exc())
            return
        # The timer is quicker than update_display, which Live calls about ten times a second. If this
        # Live has no timer, update_display alone is enough.
        try:
            self._timer = Live.Base.Timer(callback=self._pump, interval=20, repeat=True, start=True)
        except Exception as e:
            self.log("no timer here (%s), using the slower clock" % e)

    # --- what Live calls ---

    def update_display(self):
        self._pump()

    def disconnect(self):
        self._closed = True
        try:
            if self._timer is not None:
                self._timer.stop()
        except Exception:
            pass
        self._end_job()
        for s in (self._client, self._door):
            if s is not None:
                s.close()
        self._client = self._door = None
        try:
            os.remove(self._file)
        except OSError:
            pass

    def build_midi_map(self, handle):
        pass

    def receive_midi(self, message):
        pass

    def connect_script_instances(self, scripts):
        pass

    def port_settings_changed(self):
        pass

    def refresh_state(self):
        pass

    def can_lock_to_devices(self):
        return False

    def suggest_input_port(self):
        return ""

    def suggest_output_port(self):
        return ""

    def suggest_map_mode(self, cc, channel):
        return -1

    def suggest_needs_takeover(self, cc, channel):
        return True

    def supports_pad_translation(self):
        return False

    # --- the door ---

    def log(self, text):
        try:
            self._c.log_message("OpenataTestRobot: " + str(text))
        except Exception:
            pass

    def _open(self):
        for port in PORTS:
            s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            if hasattr(socket, "SO_EXCLUSIVEADDRUSE"):
                s.setsockopt(socket.SOL_SOCKET, socket.SO_EXCLUSIVEADDRUSE, 1)
            try:
                s.bind(("127.0.0.1", port))
                s.listen(2)
            except OSError:
                s.close()
                continue
            s.setblocking(False)
            self._door, self._key = s, os.urandom(24).hex()
            part = self._file + ".part"
            with open(part, "w", encoding="utf-8") as f:
                json.dump({"port": port, "key": self._key, "process": os.getpid(), "started": time.time(), "version": VERSION}, f)
            os.replace(part, self._file)
            self.log("waiting for a client on 127.0.0.1:%d" % port)
            return
        raise OSError("no free port between %d and %d" % (PORTS[0], PORTS[-1]))

    def _pump(self):
        # Loading a device can make Live call its clock again from inside. Then the inner call returns.
        if self._inside or self._closed:
            return
        self._inside = True
        try:
            self._receive()  # first, to notice that an old client has gone
            self._accept()
            self._receive()
            self._work()
            self._send()
        except Exception:
            self.log(traceback.format_exc())
            self._drop()
        finally:
            self._inside = False

    def _accept(self):
        if self._door is None:
            return
        try:
            s, _ = self._door.accept()
        except (BlockingIOError, InterruptedError):
            s = None
        except OSError as e:
            self.log("door: %s" % e)
            s = None
        if s is not None:
            if self._client is not None:
                s.close()  # one client at a time
            else:
                s.setblocking(False)
                self._client, self._in, self._out, self._known, self._since = s, b"", b"", False, time.time()
        if self._client is not None and not self._known and time.time() - self._since > 5:
            self._drop()

    def _receive(self):
        while self._client is not None:
            try:
                got = self._client.recv(65536)
            except (BlockingIOError, InterruptedError):
                return
            except OSError:
                return self._drop()
            if not got:
                return self._drop()
            self._in += got
            if len(self._in) > (LONGEST_LINE if self._known else 4096):
                return self._drop()

    def _drop(self):
        self._end_job()
        if self._client is not None:
            try:
                self._client.close()
            except OSError:
                pass
        self._client, self._in, self._out, self._known = None, b"", b"", False
        self.commands.allow("nothing")

    def _end_job(self):
        job, self._job = self._job, None
        if job:
            try:
                job[1].close()  # runs the clean-up of the command
            except Exception:
                self.log(traceback.format_exc())
            self.commands.close_step()

    def _work(self):
        end = time.time() + SLICE
        while self._client is not None and time.time() < end:
            if self._job is None:
                line, sep, rest = self._in.partition(b"\n")
                if not sep:
                    return
                self._in = rest
                self._begin(line)
                if self._job is None:
                    continue
            number, steps = self._job
            try:
                while True:
                    if next(steps) is not MORE:
                        self._heartbeat(number)
                        return
                    if time.time() > end:
                        self._heartbeat(number)
                        return
            except StopIteration as e:
                self._finish(number, True, e.value)
            except Refusal as e:
                self._finish(number, False, {"kind": e.kind, "text": str(e)})
            except Exception as e:
                self.log(traceback.format_exc())
                self._finish(number, False, {"kind": "error", "text": "%s: %s" % (type(e).__name__, e), "where": traceback.format_exc()[-1500:]})

    def _begin(self, line):
        try:
            ask = json.loads(line.decode("utf-8"))
            number, name, args = ask.get("id"), ask.get("do"), ask.get("args") or {}
        except Exception:
            ask = None
        if not self._known:
            # Anything but the right key as the first line ends the connection, web pages included.
            if isinstance(ask, dict) and name == "hello" and isinstance(args.get("key"), str) and _same(args["key"], self._key):
                self._known, self._wrong = True, 0
                return self._answer({"id": number, "ok": True, "result": {"robot": VERSION}})
            self._wrong += 1
            self.log("refused a client without the right key")
            self._drop()
            if self._wrong >= WRONG_KEYS and self._door is not None:
                self.log("too many wrong keys, closing. Choose the control surface again to restart")
                self._door.close()
                self._door = None
            return
        if not isinstance(ask, dict):
            return self._answer({"id": None, "ok": False, "error": {"kind": "error", "text": "This line is not JSON."}})
        self._beat = time.time()
        self._job = (number, self.commands.start(name, args))

    def _finish(self, number, ok, value):
        self._job = None
        self._answer({"id": number, "ok": ok, "result" if ok else "error": value})

    def _heartbeat(self, number):
        if time.time() - self._beat > 1.0:
            self._beat = time.time()
            self._answer({"id": number, "busy": True})

    def _answer(self, what):
        self._out += json.dumps(what).encode("utf-8") + b"\n"

    def _send(self):
        while self._client is not None and self._out:
            try:
                n = self._client.send(self._out[:65536])
            except (BlockingIOError, InterruptedError):
                return
            except OSError:
                return self._drop()
            self._out = self._out[n:]
