"""The door: who gets in, and what happens to the others. With the stand-in as its own program."""
import contextlib
import json
import os
import socket
import time
import unittest

import helpers
from client import Client, LiveGone, RobotError


class Door(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.live = helpers.StandIn().start()

    @classmethod
    def tearDownClass(cls):
        cls.live.end()

    def raw(self, data):
        c = helpers.read_json(os.path.join(self.live.work, "connection.json"))
        s = socket.create_connection(("127.0.0.1", c["port"]), 5)
        s.settimeout(5)
        s.sendall(data)
        try:
            return s.recv(1000)
        except ConnectionError:
            return b""
        finally:
            s.close()

    def test_wrong_key_and_web_pages_get_no_answer(self):
        ask = lambda key: json.dumps({"id": 1, "do": "hello", "args": {"key": key}}).encode() + b"\n"
        for data in (ask("wrong"), ask(""), ask(None), b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n", b"\xff\xfe\n", b"[]\n", b'{"id": 1, "do": "about"}\n', b"x" * 5000):
            self.assertEqual(self.raw(data), b"", data[:30])
        with contextlib.closing(Client(self.live.work).wait(5, lambda t: None, 0.05)) as c:
            self.assertEqual(c.do("about")["live"], "12.3.6")

    def test_listens_on_this_computer_only(self):
        c = helpers.read_json(os.path.join(self.live.work, "connection.json"))
        want = "0100007F:%04X" % c["port"]
        with open("/proc/net/tcp") as f:
            mine = [l.split()[1] for l in f if l.split()[3] == "0A" and l.split()[1].endswith(":%04X" % c["port"])]
        self.assertEqual(mine, [want])

    def test_one_client_at_a_time_and_the_next_one_after(self):
        a = Client(self.live.work).connect()
        with self.assertRaises(LiveGone):
            Client(self.live.work).connect()
        self.assertTrue(a.do("about"))
        a.close()
        Client(self.live.work).wait(5, lambda t: None, 0.05).close()

    def test_permission_ends_with_the_connection(self):
        a = Client(self.live.work, "empty").wait(5, lambda t: None, 0.05)
        a.do("new_track", kind="midi", name="x")
        a.do("clean")
        a.close()
        b = Client(self.live.work).wait(5, lambda t: None, 0.05)
        with self.assertRaises(RobotError) as e:
            b.do("new_track", kind="midi", name="x")
        self.assertEqual(e.exception.kind, "not my set")
        b.close()

    def test_a_lost_client_leaves_no_open_step_and_no_armed_track(self):
        a = Client(self.live.work, "empty").wait(5, lambda t: None, 0.05)
        t = a.do("new_track", kind="audio", name="x")["track"]
        a.do("audio_clip", track=t, file=helpers.Session(self.live.work).test_sound(16000))
        a.sock.sendall(json.dumps({"id": 99, "do": "record", "args": {"sources": [t], "beats": 400}}).encode() + b"\n")
        time.sleep(0.3)
        a.close()
        b = Client(self.live.work, "empty").wait(5, lambda t: None, 0.05)
        b.do("stop")
        b.do("clean")
        self.assertEqual(len(b.do("about")["tracks"]), 4)
        b.close()

    def test_key_file_goes_away_with_the_robot(self):
        with helpers.StandIn() as w:
            w.start()
            path = os.path.join(w.work, "connection.json")
            first = helpers.read_json(path)["key"]
            self.assertEqual(len(first), 48)
            with open(w.options["stop"], "w"):
                pass
            w.program.wait(10)
            self.assertFalse(os.path.exists(path))
            os.remove(w.options["stop"])
            w.start()
            self.assertNotEqual(helpers.read_json(path)["key"], first)

    def test_closes_after_ten_wrong_keys(self):
        with helpers.StandIn() as w:
            w.start()
            live, type(self).live = self.live, w
            try:
                for _ in range(10):
                    self.assertEqual(self.raw(b"wrong\n"), b"")
                time.sleep(0.2)
                with self.assertRaises(LiveGone):
                    Client(w.work).connect()
            finally:
                type(self).live = live

    def test_works_with_the_slow_clock_alone(self):
        with helpers.StandIn() as w:
            w.start(missing_names=["Base.Timer"])
            with contextlib.closing(Client(w.work).wait(5, lambda t: None, 0.05)) as c:
                self.assertEqual(c.do("about")["edition"], "Suite")


if __name__ == "__main__":
    unittest.main()
