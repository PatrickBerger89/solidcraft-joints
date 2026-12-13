"""Fait une image de présentation : de vrais joints construits par le plugin, plats et toriques,
de tailles et de couleurs différentes, posés sur une table, rendus par SolidCraft.

    python outils/scene.py <solidcraft-cli> <paquet du plugin (dossier)> <dossier de travail>

L'image est écrite dans le dossier de travail : scene.png.
"""
import json
import math
import shutil
import subprocess
import sys
from pathlib import Path

CLI, PACKAGE, WORK = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])

# Des couleurs de filaments TPU courants.
PALETTE = ["#2b2b2b", "#c8372d", "#3a6fc4", "#f28c38", "#e9e4d4", "#5aa469", "#f2c14e"]


def flat(**o):
    return ("plat", o)


def ring(**o):
    return ("torique", o)


# Chaque joint : son entrée et ses réglages, sa place (x, y) et son tour (degrés).
ITEMS = [
    (flat(shape="rect", length=160, width=100, holes_long=3, holes_short=1), -250, 200, 8),
    (flat(outer_d=150, inner_d=100, holes=6, pcd=125, screw=6), -40, 215, 0),
    (flat(shape="rect", length=120, width=50, corner=25, border=8, holes_long=0), 150, 225, -15),
    (flat(outer_d=120, inner_d=0, holes=8, pcd=100), 320, 195, 0),
    (ring(inner_d=80, cs=4), -310, 35, 0),
    (ring(section="square", inner_d=70, cs=4), -175, 45, 0),
    (flat(shape="rect"), 0, 45, -10),
    (flat(), 170, 40, 0),
    (ring(inner_d=50, cs=3), 305, 55, 0),
    (ring(inner_d=30, cs=2.5), -330, -105, 0),
    (ring(inner_d=40, cs=3), -235, -115, 0),
    (ring(section="square", inner_d=25, cs=3), -140, -105, 0),
    (flat(outer_d=60, inner_d=30, holes=3, pcd=45, screw=4), -25, -115, 20),
    (flat(shape="rect", length=90, width=90, corner=10, border=12, holes_long=2, holes_short=1), 130, -120, 12),
    (ring(section="square", inner_d=60, cs=3), 290, -110, 0),
]


def place(x, y, deg):
    t = math.radians(deg)
    c, s = math.cos(t), math.sin(t)
    return [c, -s, 0, x, s, c, 0, y, 0, 0, 1, 0]


def cli(*args):
    r = subprocess.run([CLI, *map(str, args)], capture_output=True, text=True, encoding="utf-8")
    if r.returncode:
        raise SystemExit(f"{args[:3]}: {r.stderr or r.stdout}")
    return r.stdout


def build():
    plugin = WORK / "plugin"
    shutil.rmtree(plugin, ignore_errors=True)
    shutil.copytree(PACKAGE, plugin)
    tests = plugin / "tests"
    shutil.rmtree(tests, ignore_errors=True)
    tests.mkdir()
    for n, ((entry, params), *_) in enumerate(ITEMS):
        (tests / f"joint-{n + 1:02}.json").write_text(json.dumps({"entry": entry, "description": f"joint-{n + 1:02}", "params": params, "expect": {}}), encoding="utf-8")
    out = WORK / "dessins"
    shutil.rmtree(out, ignore_errors=True)
    cli("plugin", "test", plugin, "--out", out)
    return out


def bodies(design):
    ev = design.with_suffix(".eval.json")
    cli("eval", design, "--json-out", ev, "--quiet")
    return [b["name"] for b in json.loads(ev.read_text(encoding="utf-8"))["bodies"]]


if __name__ == "__main__":
    WORK.mkdir(parents=True, exist_ok=True)
    designs = build()
    colours, inserts, seen = [], [], set()
    for n, (_, x, y, deg) in enumerate(ITEMS):
        name = f"joint-{n + 1:02}"
        design = designs / f"{name}.sc"
        inserts.append({"command": "component.insert_design", "params": {"path": str(design), "name": name, "to_matrix": place(x, y, deg)}})
        for b in bodies(design):
            assert b not in seen, f"deux corps s'appellent {b} : changez une cote"
            seen.add(b)
            colours += ["--body", f"{b}:color={PALETTE[(n * 3) % len(PALETTE)]}"]
    scene = WORK / "scene.json"
    scene.write_text(json.dumps({"commands": inserts}), encoding="utf-8")
    saved = WORK / "scene.sc"
    cli("run", scene, "--save", saved, "--quiet")
    camera = {"target": [0, 50, 0], "yaw": -0.45, "pitch": 0.75, "distance": 780}
    cli("snapshot", saved, "--out", WORK / "scene.png", "--width", 2400, "--height", 1500, "--camera", json.dumps(camera), "--no-grid", "--no-axes", "--quality", "fine", *colours)
    print(WORK / "scene.png")
