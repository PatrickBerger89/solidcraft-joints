"""Dessine les trois coupes de gorge de la fenêtre du joint torique (une par usage), avec des
lettres à la place des cotes : la fenêtre donne leur valeur sous « Usage ».

SolidCraft montre ces images en petit (environ 170 points de large dans l'aperçu de la liste) :
le dessin est serré sur la gorge, les traits épais et les lettres grandes.

    python outils/dessins.py <dossier de sortie>

Écrit aussi les images des listes « Forme » du joint plat (forme-ronde.png, forme-rectangle.png,
vues de dessus) et « Section » du joint torique (section-ronde.png, section-carree.png, l'anneau
coupé par son axe).

Écrit gorge-plat.png, gorge-axe.png et gorge-alesage.png, en 512 × 384.
"""
import sys
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.patheffects as pe
import matplotlib.pyplot as plt
from matplotlib.patches import Circle, Ellipse, FancyBboxPatch, Polygon, Rectangle

OUT = Path(sys.argv[1])
INK, FILL, FILL2, RING, RING_EDGE, CARD = "#34465b", "#d5dce6", "#e6ebf1", "#328bd3", "#1f5f96", "#ffffff"
HALO = [pe.withStroke(linewidth=7, foreground="white")]
plt.rcParams["hatch.linewidth"] = 1.4
plt.rcParams["hatch.color"] = "#8a98ab"

CS = 1.6  # le cordon, en unités du dessin
L = 1.35 * CS
P_FACE, P_RADIAL = 0.75 * CS, 0.8 * CS
RING_W = 1.1 * CS  # le joint écrasé, plus large que haut
XC = 0.8  # le milieu de la gorge
X0, X1 = -2.45, 4.4  # les pièces, coupées à gauche et à droite ; la marge de gauche pour les Ø


def zigzag(x0, x1, y, n=8, h=0.14):
    """Une ligne de coupure de x0 à x1 à la hauteur y."""
    return [(x0 + (x1 - x0) * i / n, y + ((h if i % 2 else -h) if 0 < i < n else 0)) for i in range(n + 1)]


def part(ax, pts, hatch, fill):
    ax.add_patch(Polygon(pts, closed=True, facecolor=fill, edgecolor=INK, hatch=hatch, linewidth=3.2, joinstyle="round"))


def ring(ax, y, h):
    ax.add_patch(Ellipse((XC, y), RING_W, h, facecolor=RING, edgecolor=RING_EDGE, linewidth=2.5, zorder=3))


def line(ax, a, b):
    ax.plot([a[0], b[0]], [a[1], b[1]], color=INK, linewidth=2.0, path_effects=HALO, zorder=4, solid_capstyle="butt")


def arrow(ax, a, b, both):
    ax.annotate("", xy=b, xytext=a, zorder=5,
                arrowprops=dict(arrowstyle="<|-|>" if both else "-|>", color=INK, lw=2.4, mutation_scale=24, shrinkA=0, shrinkB=0,
                                path_effects=HALO))


def label(ax, text, at):
    ax.text(*at, text, ha="center", va="center", fontsize=42, fontweight="bold", color=INK, zorder=6,
            bbox=dict(boxstyle="round,pad=0.12", facecolor="white", edgecolor="none"))


def dim(ax, a, b, letter, at):
    """Une cote de a à b, flèches aux deux bouts, et sa lettre en `at`."""
    arrow(ax, a, b, True)
    label(ax, letter, at)


def leader(ax, tip, letter, at):
    """Un renvoi : une flèche de la lettre vers une surface dont la lettre donne le diamètre."""
    arrow(ax, at, tip, False)
    label(ax, "Ø" + letter, at)


def figure():
    fig = plt.figure(figsize=(5.12, 3.84), dpi=100)
    fig.patch.set_facecolor(CARD)
    ax = fig.add_axes([0, 0, 1, 1])
    ax.set_xlim(-4.4, 4.4)
    ax.set_ylim(0, 6.6)
    ax.set_aspect("equal")
    ax.axis("off")
    return fig, ax


def save(fig, name):
    fig.savefig(OUT / name, dpi=100, facecolor=CARD)
    plt.close(fig)


def face():
    """Écrasé à plat : la gorge dans la face d'une pièce, le couvercle posé dessus."""
    fig, ax = figure()
    top = 3.7
    bottom = top - P_FACE
    a, b = XC - L / 2, XC + L / 2
    part(ax, [*zigzag(X0, X1, 0.7), (X1, top), (b, top), (b, bottom), (a, bottom), (a, top), (X0, top)], "//", FILL)
    part(ax, [(X0, top), (X1, top), *reversed(zigzag(X0, X1, 5.8))], "\\\\", FILL2)
    ring(ax, (top + bottom) / 2, P_FACE)
    line(ax, (b, bottom), (b + 1.25, bottom))
    dim(ax, (b + 1.0, bottom), (b + 1.0, top), "P", (b + 1.8, (top + bottom) / 2))
    line(ax, (a, bottom), (a, 1.45))
    line(ax, (b, bottom), (b, 1.45))
    dim(ax, (a, 1.85), (b, 1.85), "L", (XC, 1.15))
    leader(ax, (a, (top + bottom) / 2), "D", (-3.45, 2.2))
    save(fig, "gorge-plat.png")


def radial(groove_in_shaft):
    """Sur un axe (gorge dans l'axe) ou dans un alésage (gorge dans l'alésage)."""
    fig, ax = figure()
    shaft, bore = 3.0, 3.3
    a, b = XC - L / 2, XC + L / 2
    ax.plot([-4.3, 4.3], [0.22, 0.22], color=INK, linewidth=1.6, dashes=(8, 3, 2, 3))  # l'axe
    if groove_in_shaft:
        bottom = bore - P_RADIAL
        part(ax, [*zigzag(X0, X1, 0.65), (X1, shaft), (b, shaft), (b, bottom), (a, bottom), (a, shaft), (X0, shaft)], "//", FILL)
        part(ax, [(X0, bore), (X1, bore), *reversed(zigzag(X0, X1, 5.9))], "\\\\", FILL2)
        ring(ax, (bottom + bore) / 2, P_RADIAL)
        line(ax, (b, bottom), (b + 1.25, bottom))
        dim(ax, (b + 1.0, bottom), (b + 1.0, bore), "P", (b + 1.8, (bottom + bore) / 2))
        line(ax, (a, bottom), (a, 1.35))
        line(ax, (b, bottom), (b, 1.35))
        dim(ax, (a, 1.6), (b, 1.6), "L", (XC, 0.95))
        leader(ax, (a + 0.2, bottom), "F", (-3.45, 1.75))
        leader(ax, (-1.6, bore), "B", (-3.45, 4.6))
        save(fig, "gorge-axe.png")
    else:
        top = shaft + P_RADIAL
        part(ax, [*zigzag(X0, X1, 0.65), (X1, shaft), (X0, shaft)], "//", FILL)
        part(ax, [(X0, bore), (a, bore), (a, top), (b, top), (b, bore), (X1, bore), *reversed(zigzag(X0, X1, 6.2))], "\\\\", FILL2)
        ring(ax, (shaft + top) / 2, P_RADIAL)
        line(ax, (b, top), (b + 1.25, top))
        dim(ax, (b + 1.0, shaft), (b + 1.0, top), "P", (b + 1.8, (shaft + top) / 2))
        line(ax, (a, top), (a, top + 0.95))
        line(ax, (b, top), (b, top + 0.95))
        dim(ax, (a, top + 0.7), (b, top + 0.7), "L", (XC, top + 1.35))
        leader(ax, (-1.6, shaft), "A", (-3.45, 1.7))
        leader(ax, (a + 0.2, top), "F", (-3.45, 5.0))
        save(fig, "gorge-alesage.png")


def flat(rect):
    """Le joint plat vu de dessus : une bride ronde à 6 trous, ou un cadre à 8 trous."""
    fig, ax = figure()
    c = (0.0, 3.3)
    hole = dict(facecolor=CARD, edgecolor=RING_EDGE, linewidth=2.2, zorder=4)
    if rect:
        hx, hy, band, r = 3.9, 2.8, 0.95, 0.6
        ax.add_patch(FancyBboxPatch((c[0] - hx + r, c[1] - hy + r), 2 * (hx - r), 2 * (hy - r), boxstyle=f"round,pad={r}",
                                    facecolor=RING, edgecolor=RING_EDGE, linewidth=2.8, zorder=2))
        ax.add_patch(Rectangle((c[0] - hx + band, c[1] - hy + band), 2 * (hx - band), 2 * (hy - band), facecolor=CARD, edgecolor=RING_EDGE, linewidth=2.8, zorder=3))
        ax_, ay = hx - band / 2, hy - band / 2
        for x in (-ax_, 0, ax_):
            for y in (-ay, ay):
                ax.add_patch(Circle((c[0] + x, c[1] + y), 0.2, **hole))
        for x in (-ax_, ax_):
            ax.add_patch(Circle((c[0] + x, c[1]), 0.2, **hole))
        save(fig, "forme-rectangle.png")
    else:
        ax.add_patch(Circle(c, 3.0, facecolor=RING, edgecolor=RING_EDGE, linewidth=2.8, zorder=2))
        ax.add_patch(Circle(c, 1.7, facecolor=CARD, edgecolor=RING_EDGE, linewidth=2.8, zorder=3))
        import math
        for k in range(6):
            a = math.tau * k / 6 + math.pi / 2
            ax.add_patch(Circle((c[0] + 2.35 * math.cos(a), c[1] + 2.35 * math.sin(a)), 0.24, **hole))
        save(fig, "forme-ronde.png")


def section(square):
    """L'anneau coupé par son axe : deux sections, rondes ou carrées, et le bord de l'anneau derrière."""
    fig, ax = figure()
    r, cs, y = 2.8, 2.1, 3.3
    ax.plot([0, 0], [0.5, 6.1], color=INK, linewidth=1.6, dashes=(8, 3, 2, 3))  # l'axe
    for t in (y - cs / 2, y + cs / 2):  # le bord de l'anneau, derrière la coupe
        ax.plot([-r, r], [t, t], color=RING_EDGE, linewidth=2.2, zorder=1)
    for x in (-r, r):
        if square:
            ax.add_patch(Rectangle((x - cs / 2, y - cs / 2), cs, cs, facecolor=RING, edgecolor=RING_EDGE, linewidth=2.8, hatch="//", zorder=3))
        else:
            ax.add_patch(Circle((x, y), cs / 2, facecolor=RING, edgecolor=RING_EDGE, linewidth=2.8, hatch="//", zorder=3))
    save(fig, "section-carree.png" if square else "section-ronde.png")


OUT.mkdir(parents=True, exist_ok=True)
flat(False)
flat(True)
section(False)
section(True)
face()
radial(True)
radial(False)
