"""Vérifie les joints des essais (solidcraft-cli plugin test --out DIR) contre un calcul à part :
le volume de chaque joint et son encombrement.

    python outils/verifier.py <cli> <dossier des essais>
"""
import json
import math
import subprocess
import sys
from pathlib import Path

CLI, DIR = sys.argv[1], Path(sys.argv[2])
TESTS = Path(__file__).resolve().parent.parent / "plugins" / "joints" / "tests"
DEFAULTS = {
    "plat": {"shape": "round", "outer_d": 80.0, "inner_d": 50.0, "length": 100.0, "width": 60.0, "border": 10.0, "corner": 5.0,
             "holes": 4, "pcd": 65.0, "holes_long": 2, "holes_short": 0, "screw": 5.0, "clearance": 0.2, "thickness": 1.5},
    "torique": {"section": "round", "inner_d": 40.0, "cs": 3.0, "usage": "face"},
}


def case(name):
    c = json.loads((TESTS / f"{name}.json").read_text(encoding="utf-8"))
    p = {k[:-3] if k.endswith("_en") else k: v for k, v in c["params"].items() if k != "lang"}
    return c["entry"], {**DEFAULTS[c["entry"]], **p}


def rect(L, W, r):
    return L * W - (4 - math.pi) * r * r


def expected(entry, p):
    """Volume et encombrement x, y, z attendus."""
    if entry == "torique":
        ri, cs = p["inner_d"] / 2, p["cs"]
        if p["section"] == "square":
            v = math.pi * ((ri + cs) ** 2 - ri ** 2) * cs
        else:
            v = 2 * math.pi * (ri + cs / 2) * math.pi * cs * cs / 4
        return v, (2 * (ri + cs), 2 * (ri + cs), cs)
    e = p["thickness"]
    hole = math.pi * (p["screw"] + 2 * p["clearance"]) ** 2 / 4
    if p["shape"] == "rect":
        L, W, b, r = p["length"], p["width"], p["border"], p["corner"]
        nl, ns = p["holes_long"], p["holes_short"]
        n = 2 * nl + 2 * ns
        area = rect(L, W, r) - rect(L - 2 * b, W - 2 * b, max(r - b, 0)) - n * hole
        return area * e, (L, W, e)
    D, d = p["outer_d"], p["inner_d"]
    area = math.pi * (D * D - d * d) / 4 - p["holes"] * hole
    return area * e, (D, D, e)


fails = 0


def check(label, got, want, tol):
    global fails
    ok = abs(got - want) <= tol
    fails += not ok
    print(f"  {'ok ' if ok else 'ÉCHEC'} {label} : {got:.3f} (attendu {want:.3f} ± {tol:.3f})")


for design in sorted(DIR.glob("*.sc")):
    entry, p = case(design.stem)
    print(design.stem)
    ev = DIR / f"{design.stem}.eval.json"
    r = subprocess.run([CLI, "eval", str(design), "--json-out", str(ev), "--quiet"], capture_output=True, text=True, encoding="utf-8")
    if r.returncode:
        raise SystemExit(f"{design.stem}: {r.stderr}")
    bodies = json.loads(ev.read_text(encoding="utf-8"))["bodies"]
    check("nombre de corps", len(bodies), 1, 0)
    b = bodies[0]
    volume, span = expected(entry, p)
    check("volume (mm³)", b["volume_mm3"], volume, max(0.5, volume * 2e-4))
    bb = b["bbox"]
    for i, axis in enumerate("xyz"):
        check(f"encombrement {axis}", bb["max"][i] - bb["min"][i], span[i], 0.01)
    check("dessous à z = 0", bb["min"][2], 0.0, 0.001)

print("Tout est bon." if not fails else f"{fails} échec(s).")
sys.exit(1 if fails else 0)
