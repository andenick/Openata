"""Bridge. It needs one object that the builder does not make, node.script, so it brings its own small Patch.

build.py also writes agent/common-tone-live-mcp.js, the program for the agent's side, next to the device folders.
"""
import json
import re
from dataclasses import dataclass

from builder import Choice, Device, Group, Toggle, container
from builder.device import Patch

SCRIPT_FLAG = 0x08          # what the frozen file of a node.script carries in a real device (research 05, section 2.3)


class BridgePatch(Patch):
    def audio_effect(self):
        """Sound passes through untouched. Beside it: node.script <-> logic -> display and Access control."""
        plug, out = self.add("plugin~", 20, 420, 2, 2, ["signal"] * 2), self.add("plugout~", 20, 640, 2, 2, ["signal"] * 2)
        for i in (0, 1):
            self.line(plug, i, out, i)
        self.logic = self.script("script", 420, 510, 3)
        name = self.freeze("server", ".js", self.d.read("server.js"))
        self.node = self.add(f"node.script {name}", 420, 660, 1, 2, varname="server", textfile={"filename": name, "flags": 0, "embed": 0, "autowatch": 0},
                             saved_object_attributes={"autostart": 0, "defer": 1, "watch": 0, "node_bin_path": "", "npm_bin_path": ""})
        self.line(self.logic, 0, self.node)
        self.line(self.node, 0, self.logic)
        self.line(self.logic, 1, self.hero)
        self.line(self.device, 0, self.logic)
        on = self.add("prepend enabled", 200, 70)
        self.line(self.device, 1, on)
        self.line(on, 0, self.logic)

    def present(self):
        super().present()
        access = next(b["box"]["id"] for b in self.boxes if b["box"].get("varname") == "access")
        self.line(self.logic, 2, access)          # the script can only switch access off
        # The builder fills the bottom row first. Here Access belongs on top, and the switches read better as one column.
        where = {"access": (40, 0), "reach": (84, 0), "auto_off": (128, 0), "notes": (27, 1), "devices": (49, 1), "launch": (71, 1), "create": (93, 1), "protect": (135, 1)}
        cards = [b["box"]["presentation_rect"] for b in self.boxes if b["box"]["maxclass"] == "panel"][1:]
        for b in (b["box"] for b in self.boxes):
            name = b.get("varname", "")
            y, card = where.get(name.removeprefix("label_"), (0, 0))
            if y:
                label = name.startswith("label_")
                b["presentation_rect"] = [cards[card][0] + (3 if label else 4), y - 15 if label else y, 98 if label else 96, 14 if label else 18]


@dataclass
class Bridge(Device):
    def javascript(self, kind):
        if kind != "script":
            return super().javascript(kind)
        head = f"// {self.name}, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\n"
        head += "var P = " + json.dumps({p.id: p.default for p in self.params}) + ";\n"
        head += "var TOOLS = " + json.dumps(json.loads(self.read("tools.json")), separators=(",", ":")) + ";\n"
        return head + "function param(id, value) { P[id] = value; changed(id, value); }\n" + self.read(self.script)

    def build(self):
        patch = BridgePatch(self)
        files = [(name, cc, data, SCRIPT_FLAG if name.startswith("ct-bridge-server-") else 0) for name, cc, data in patch.files]
        return patch.doc, container.pack(container.KINDS[self.type], self.name, patch.doc, files)

    def beside(self):
        """The agent's side as one file, with the table of tools inside."""
        tools = json.dumps(json.loads(self.read("tools.json")), separators=(",", ":"))
        code, n = re.subn(r"/\*@tools\*/.*?/\*@\*/", lambda _: tools, self.read("mcp.js"), flags=re.S)
        if n != 1:
            raise ValueError("mcp.js has lost its place for the tools")
        return {"agent/common-tone-live-mcp.js": code.encode()}


DEVICE = Bridge(
    name="Bridge", type="audio_effect", family="Utility",
    summary="Lets an AI agent on this computer read the Live Set and, if you allow it, change it. Off until you switch it on. The sound is not touched.",
    params=[
        Choice("access", "Access", "What agents on this computer may do. Read lets them look at the Set. Control also lets them change it. It goes back to Off each time the Set opens, and nothing in the Set can switch it on.", ("Off", "Read", "Control"), 0),
        Choice("reach", "Reach", "Where agents may make changes when Access is Control: anywhere in the Set, or only on the track that this device is on.", ("Whole Set", "This Track"), 0),
        Toggle("notes", "Allow Notes", "Agents may write notes into MIDI clips when Access is Control.", 1, short="Notes"),
        Toggle("devices", "Allow Devices", "Agents may turn the controls of devices, and volume, pan and sends, when Access is Control.", 1, short="Devices"),
        Toggle("launch", "Allow Launch", "Agents may start and stop clips and scenes when Access is Control. Switch it off while you perform.", 1, short="Launch"),
        Toggle("create", "Allow Create", "Agents may add clips to empty slots and add scenes when Access is Control. They can never replace a clip.", 1, short="Create"),
        Toggle("protect", "Protect Notes", "On: agents may add notes but not remove or change yours. Off: they may, and you can undo it.", 0, short="Protect"),
        Choice("auto_off", "Auto Off", "Access goes back to Off when no agent has asked for anything for this long.", ("Never", "15 min", "1 h", "4 h"), 2),
    ],
    groups=[Group("Agent", ["access", "reach", "auto_off"]), Group("May change", ["notes", "devices", "launch", "create", "protect"])],
    macros=["access", "reach", "notes", "devices", "launch", "create", "protect", "auto_off"],
    script="logic.js", hero="hero.js", hero_size=196,
)
