"""Results of one check: written after every single item, so that nothing is lost when Live stops."""
import json
import os
import time

WORDS = {"pass": "pass", "fail": "FAIL", "look": "a person must look", "crash": "LIVE STOPPED", "skip": "not tried", "running": "running"}


class Results:
    def __init__(self, work, check, title):
        self.folder = os.path.join(work, "results")
        os.makedirs(self.folder, exist_ok=True)
        self.path = os.path.join(self.folder, check + ".json")
        self.data = {"check": check, "title": title, "about": {}, "items": {}}
        if os.path.isfile(self.path):
            with open(self.path, encoding="utf-8") as f:
                self.data = json.load(f)
        self.data["title"] = title
        # Whatever was running when we last stopped took Live with it, or was cut off by hand.
        for k, v in self.data["items"].items():
            if v["verdict"] == "running":
                v.update(verdict="crash", notes=["Live or the check stopped here. Not tried again by itself; use --again to do so."])
        self.save()

    def about(self, **what):
        self.data["about"].update(what)
        self.save()

    def todo(self, keys, again=()):
        """What is still open. `again`: names, verdicts or 'all' to do once more."""
        return [k for k in keys if k not in self.data["items"] or "all" in again or k in again or self.data["items"][k]["verdict"] in again]

    def begin(self, key):
        self.data["items"][key] = {"verdict": "running", "notes": [], "numbers": {}, "at": time.strftime("%Y-%m-%d %H:%M:%S")}
        self.save()

    def end(self, key, verdict, notes=(), **numbers):
        self.data["items"][key] = {"verdict": verdict, "notes": list(notes), "numbers": numbers, "at": time.strftime("%Y-%m-%d %H:%M:%S")}
        self.save()

    def count(self):
        out = {}
        for v in self.data["items"].values():
            out[v["verdict"]] = out.get(v["verdict"], 0) + 1
        return out

    def save(self):
        for path, text in ((self.path, json.dumps(self.data, ensure_ascii=False, indent=1)), (self.path[:-5] + ".md", self.table())):
            with open(path + ".part", "w", encoding="utf-8") as f:
                f.write(text)
            os.replace(path + ".part", path)

    def table(self):
        items = self.data["items"]
        cols = []
        for v in items.values():
            cols += [k for k, x in v["numbers"].items() if k not in cols and not isinstance(x, (dict, list))]
        cell = lambda x: "" if x is None else ("%.2f" % x if isinstance(x, float) else str(x)).replace("|", "/").replace("\n", " ")
        out = ["# " + self.data["title"], ""]
        out += ["- %s: %s" % (k, cell(v)) for k, v in self.data["about"].items() if not isinstance(v, (dict, list))]
        out += ["- " + ", ".join("%s: %d" % (WORDS[k], n) for k, n in sorted(self.count().items())), ""]
        out += ["| What | Result | %s Notes |" % "".join(c.replace("_", " ") + " | " for c in cols), "|---|---|" + "---|" * (len(cols) + 1)]
        for k, v in items.items():
            out.append("| %s | %s | %s%s |" % (cell(k), WORDS[v["verdict"]], "".join(cell(v["numbers"].get(c)) + " | " for c in cols), cell("; ".join(v["notes"]))))
        return "\n".join(out) + "\n"
