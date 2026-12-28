"""The .amxd container: write and read, frozen and unfrozen. Layout from Inputs/research/05_max_for_live.md, section 2."""
import json
import struct

FIXED_TIME = 3590052493          # seconds since 1904; fixed so that builds are reproducible
KINDS = {"audio_effect": b"aaaa", "instrument": b"iiii", "midi_effect": b"mmmm", "midi_transformation": b"natt", "midi_generator": b"nagg"}


def _be(*a):
    return struct.pack(">%dI" % len(a), *a)


def _le(n):
    return struct.pack("<I", n)


def _sub(cc, body):
    return cc + _be(8 + len(body)) + body


def patcher_bytes(doc):
    return json.dumps(doc, indent="\t", ensure_ascii=False).encode() + b"\n\0"


def _wrap(kind, meta, payload):
    return b"ampf" + _le(4) + kind + (b"" if meta is None else b"meta" + _le(4) + _le(meta)) + b"ptch" + _le(len(payload)) + payload


def pack(kind, name, doc, files=()):
    """files: [(file name, 4-byte type, bytes[, flag])]. Without files the device is unfrozen, plain JSON."""
    if not files:
        return _wrap(kind, 0, patcher_bytes(doc))
    return frozen(kind, [(name + ".amxd", b"JSON", patcher_bytes(doc), 0x11, FIXED_TIME), *[(*f[:3], f[3] if len(f) > 3 else 0, FIXED_TIME) for f in files]])


def frozen(kind, files, meta=7):
    """files: [(name, 4-byte type, bytes, flag, time)], the device itself first."""
    body = entries = b""
    for fname, cc, data, flag, time in files:
        n = fname.encode() + b"\0"
        n += b"\0" * (-len(n) % 4)
        entries += _sub(b"dire", _sub(b"type", cc) + _sub(b"fnam", n) + _sub(b"sz32", _be(len(data))) + _sub(b"of32", _be(16 + len(body)))
                        + _sub(b"vers", _be(0)) + _sub(b"flag", _be(flag)) + _sub(b"mdat", _be(time)))
        body += data
    return _wrap(kind, meta, b"mx@c" + _be(16, 0, 16 + len(body)) + body + _sub(b"dlst", entries))


def _chunks(data, order, inclusive):
    i = 0
    while i < len(data):
        if i + 8 > len(data):
            raise ValueError(f"truncated chunk header at {i}")
        cc, n = data[i:i + 4], struct.unpack(order + "I", data[i + 4:i + 8])[0] - (8 if inclusive else 0)
        if n < 0 or i + 8 + n > len(data):
            raise ValueError(f"chunk {cc!r} at {i} runs past the end")
        yield cc, data[i + 8:i + 8 + n]
        i += 8 + n


def unpack(data):
    """Return {kind, meta, doc, files: [{name, type, data, flag, offset, mdat}]}. Raises ValueError on any broken byte."""
    outer = dict(_chunks(data, "<", False))
    if b"ampf" not in outer or b"ptch" not in outer:
        raise ValueError("not an .amxd: ampf or ptch chunk missing")
    pay, files = outer[b"ptch"], []
    main = pay
    if pay[:4] == b"mx@c":
        head, zero, at = struct.unpack(">3I", pay[4:16])
        if head != 16 or zero != 0:
            raise ValueError("unexpected frozen header")
        (cc, listing), = _chunks(pay[at:], ">", True)
        if cc != b"dlst":
            raise ValueError("dlst missing")
        for cc, entry in _chunks(listing, ">", True):
            e = dict(_chunks(entry, ">", True))
            num = {k: struct.unpack(">I", e[k.encode()])[0] for k in ("sz32", "of32", "flag", "mdat")}
            files.append(dict(name=e[b"fnam"].split(b"\0")[0].decode(), type=e[b"type"], data=pay[num["of32"]:num["of32"] + num["sz32"]], flag=num["flag"], offset=num["of32"], mdat=num["mdat"]))
        main = files[0]["data"]
    doc = json.JSONDecoder().raw_decode(main.decode("utf-8", "replace"))[0]
    return dict(kind=outer[b"ampf"], meta=struct.unpack("<I", outer[b"meta"])[0] if b"meta" in outer else None, doc=doc, main=main, files=files)
