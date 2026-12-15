"""One-time converter: README input tables to nested lists, long signatures to one parameter per line."""
import re

NOUNIT = {"unit none", "none", "-", "—", "dimensionless", "no unit", "n/a"}


def strip_dot(s):
    return s.rstrip().rstrip(".")


def item(ind, cells):
    n, t, u, m, lim = cells
    m = m.strip()
    lim = lim.strip()
    if u.strip().lower() in NOUNIT:
        um = ", no unit"
    else:
        um = ", unit " + u.strip()
    out = f"{ind}- {n} ({t}{um}): {strip_dot(m)}."
    if lim in ("", "-", "—"):
        return out
    base = m.rstrip(".")
    if lim.rstrip(".") == base:
        return out
    if lim.startswith(base + "; "):
        lim = lim[len(base) + 2:]
    return out + f" Limits: {strip_dot(lim)}."


def split(sig):
    m = re.match(r"(\s*pub fn [^(]*\()(.*)\)( -> .*)?$", sig)
    pre, args, ret = m.group(1), m.group(2), m.group(3) or ""
    parts = []
    depth = 0
    cur = ""
    for ch in args:
        if ch in "<([":
            depth += 1
        if ch in ">)]":
            depth -= 1
        if ch == "," and depth == 0:
            parts.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        parts.append(cur.strip())
    ind = re.match(r"\s*", sig).group()
    return [pre] + [ind + "    " + p + "," for p in parts] + [ind + ")" + ret]


lines = open("README.md").read().split("\n")
out = []
i = 0
while i < len(lines):
    s = lines[i]
    if s.strip() == "| Name | Type | Unit | Meaning | Limits |":
        ind = s[: len(s) - len(s.lstrip())]
        i += 2
        while i < len(lines) and lines[i].lstrip().startswith("|"):
            c = [x.strip() for x in lines[i].strip().strip("|").split(" | ")]
            assert len(c) == 5, lines[i]
            out.append(item(ind, c))
            i += 1
        continue
    if s.lstrip().startswith("pub fn ") and len(s.strip()) > 72:
        out += split(s)
    else:
        out.append(s)
    i += 1
open("README.md", "w").write("\n".join(out))
