//! L'entrée « Joint plat / Flat gasket » : un joint rond (rondelle ou bride) ou rectangulaire
//! (cadre), avec ou sans trous de vis, à imprimer à plat (z = 0 à l'épaisseur).

use crate::formulaire::{round, Spec};
use crate::forme::{circle, extrude, rect_area, rect_distance, rounded_rect, Op};
use crate::langue::Lang;
use crate::{Failure, Host};
use omicore::model::Run;
use omicore::outline::Outline;
use omicore::schema::{above, choice, int, num, opt, Field, Opt, Params, When};
use serde_json::{json, Value};
use std::f64::consts::{PI, TAU};

/// La plus fine bande de matière qu'on laisse : autour d'un trou, entre deux trous, au bord.
pub const MIN_WALL: f64 = 1.0;

const SHAPES_FR: [Opt; 2] = [
    opt("round", "Rond").image("pictures/forme-ronde.png").tip("Une rondelle, ou une bride avec ses trous sur un cercle."),
    opt("rect", "Rectangulaire").image("pictures/forme-rectangle.png").tip("Un cadre aux coins arrondis, avec ses trous le long des côtés."),
];

const SHAPES_EN: [Opt; 2] = [
    opt("round", "Round").image("pictures/forme-ronde.png").tip("A washer, or a flange with its holes on a circle."),
    opt("rect", "Rectangular").image("pictures/forme-rectangle.png").tip("A frame with rounded corners, with its holes along the sides."),
];

pub fn fields(l: Lang) -> Vec<Field> {
    let k = |key: &'static str| l.k(key);
    let t = |fr: &'static str, en: &'static str| l.t(fr, en);
    let round = || When::Is(k("shape"), "round");
    let rect = || When::Is(k("shape"), "rect");
    vec![
        choice(k("shape"), t("Forme", "Shape"), "round", if l == Lang::Fr { &SHAPES_FR } else { &SHAPES_EN }).section(t("Forme", "Shape")),
        above(k("outer_d"), t("Diamètre extérieur (mm)", "Outside diameter (mm)"), 80.0, 0.0, 2000.0).when(round()),
        num(k("inner_d"), t("Diamètre intérieur (mm)", "Inside diameter (mm)"), 50.0, 0.0, 2000.0)
            .help(t("Le diamètre du trou du milieu, en mm. 0 pour un joint plein.", "The diameter of the middle hole, in mm. 0 for a solid gasket."))
            .when(round()),
        above(k("length"), t("Longueur (mm)", "Length (mm)"), 100.0, 0.0, 2000.0).when(rect()),
        above(k("width"), t("Largeur (mm)", "Width (mm)"), 60.0, 0.0, 2000.0).when(rect()),
        above(k("border"), t("Largeur du bord (mm)", "Band width (mm)"), 10.0, 0.0, 1000.0)
            .help(t("La largeur de la bande du cadre, en mm.", "The width of the frame's band, in mm."))
            .when(rect()),
        num(k("corner"), t("Rayon des coins (mm)", "Corner radius (mm)"), 5.0, 0.0, 1000.0)
            .help(t("Le rayon des coins extérieurs, en mm. 0 pour des coins vifs.", "The radius of the outside corners, in mm. 0 for sharp corners."))
            .when(rect()),
        int(k("holes"), t("Nombre de trous", "Number of holes"), 4, 0, 64)
            .help(t("Les trous de vis, répartis sur un cercle. 0 pour aucun.", "The screw holes, spread on a circle. 0 for none."))
            .section(t("Trous de vis", "Screw holes"))
            .when(round()),
        above(k("pcd"), t("Diamètre du cercle de perçage (mm)", "Bolt circle diameter (mm)"), 65.0, 0.0, 2000.0)
            .help(t("Le diamètre du cercle qui passe par le centre des trous, en mm.", "The diameter of the circle through the holes' centres, in mm."))
            .when(round())
            .when(When::NonZero(k("holes"))),
        int(k("holes_long"), t("Trous sur chaque côté de la longueur", "Holes on each length side"), 2, 0, 50)
            .help(t(
                "Les trous de chacun des deux côtés de la longueur, coins compris : 2 met un trou à chaque coin. 0 pour aucun.",
                "The holes on each of the two length sides, corners included: 2 puts a hole in each corner. 0 for none.",
            ))
            .section(t("Trous de vis", "Screw holes"))
            .when(rect()),
        int(k("holes_short"), t("Trous en plus sur chaque côté de la largeur", "Extra holes on each width side"), 0, 0, 50)
            .help(t("Les trous de chacun des deux côtés de la largeur, entre les coins. 0 pour aucun.", "The holes on each of the two width sides, between the corners. 0 for none."))
            .when(rect()),
        above(k("screw"), t("Diamètre des vis (mm)", "Screw diameter (mm)"), 5.0, 0.0, 100.0).help(t("5 pour des vis M5.", "5 for M5 screws.")),
        num(k("clearance"), t("Jeu autour des vis (mm)", "Clearance round the screws (mm)"), 0.2, 0.0, 2.0)
            .help(t("L'espace entre la vis et le bord du trou, de chaque côté, en mm.", "The gap between the screw and the hole's edge, on each side, in mm.")),
        num(k("thickness"), t("Épaisseur (mm)", "Thickness (mm)"), 1.5, 0.4, 20.0)
            .help(t("L'épaisseur du joint, en mm. Un joint en TPU de 1 à 2 mm s'écrase bien sous les vis.", "The gasket's thickness, in mm. A TPU gasket of 1 to 2 mm squeezes well under the screws."))
            .section(t("Impression", "Printing")),
    ]
}

pub const SPEC: Spec<Plan> = Spec {
    name: "plat",
    title: "Joint plat / Flat gasket",
    ribbon: "Joint plat / Flat",
    icon: "icons/plat.svg",
    fields,
    plan,
};

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// Rayons extérieur et intérieur (0 sans trou au milieu).
    Round { ro: f64, ri: f64 },
    /// Demi-longueur, demi-largeur, rayon des coins, largeur de la bande.
    Rect { hx: f64, hy: f64, r: f64, band: f64 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub lang: Lang,
    pub shape: Shape,
    pub thickness: f64,
    /// Le diamètre des trous de vis et leurs centres.
    pub hole_d: f64,
    pub holes: Vec<[f64; 2]>,
}

impl Plan {
    /// Le rectangle intérieur du cadre : demi-côtés et rayon des coins (vifs si la bande est
    /// plus large que le rayon extérieur).
    pub fn inner(&self) -> Option<(f64, f64, f64)> {
        match self.shape {
            Shape::Rect { hx, hy, r, band } => Some((hx - band, hy - band, (r - band).max(0.0))),
            Shape::Round { .. } => None,
        }
    }

    /// L'aire du joint vu de dessus, trous compris.
    pub fn area(&self) -> f64 {
        let body = match self.shape {
            Shape::Round { ro, ri } => PI * (ro * ro - ri * ri),
            Shape::Rect { hx, hy, r, .. } => {
                let (ix, iy, ir) = self.inner().unwrap_or_default();
                rect_area(hx, hy, r) - rect_area(ix, iy, ir)
            }
        };
        body - self.holes.len() as f64 * PI * self.hole_d * self.hole_d / 4.0
    }
}

/// Les positions de `n` trous également répartis de `-a` à `a` (un seul : au milieu).
fn spread(n: u32, a: f64) -> Vec<f64> {
    match n {
        0 => vec![],
        1 => vec![0.0],
        _ => (0..n).map(|i| -a + 2.0 * a * i as f64 / (n - 1) as f64).collect(),
    }
}

/// Les positions de `n` trous entre `-a` et `a`, bouts exclus.
fn between(n: u32, a: f64) -> Vec<f64> {
    (0..n).map(|i| -a + 2.0 * a * (i + 1) as f64 / (n + 1) as f64).collect()
}

/// Le plan du joint, ou le réglage qui l'empêche et pourquoi, dans la langue `l`.
pub fn plan(p: &Params, l: Lang) -> Result<Plan, Failure> {
    let refuse = |key: &'static str, fr: String, en: String| Err(Failure::Input(key, if l == Lang::Fr { fr } else { en }));
    let n = |x: f64| l.n(x);
    let hole_d = p.num("screw") + 2.0 * p.num("clearance");
    let rh = hole_d / 2.0;
    let thickness = p.num("thickness");
    if p.choice("shape") == "rect" {
        let (hx, hy, band, r) = (p.num("length") / 2.0, p.num("width") / 2.0, p.num("border"), p.num("corner"));
        let small = hx.min(hy);
        if r > small + 1e-9 {
            return refuse("corner", format!("le rayon des coins fait {} mm au plus : la moitié du plus petit côté", n(small)), format!("the corner radius is {} mm at most: half the shorter side", n(small)));
        }
        if band > small - MIN_WALL / 2.0 + 1e-9 {
            let most = small - MIN_WALL / 2.0;
            return refuse("border", format!("le bord ferme le cadre : {} mm au plus", n(most)), format!("the band closes the frame: {} mm at most", n(most)));
        }
        let (ix, iy, ir) = (hx - band, hy - band, (r - band).max(0.0));
        let (ax, ay) = (hx - band / 2.0, hy - band / 2.0);
        let (nl, ns) = (p.int("holes_long"), p.int("holes_short"));
        let mut holes: Vec<[f64; 2]> = Vec::new();
        for x in spread(nl, ax) {
            holes.push([x, -ay]);
            holes.push([x, ay]);
        }
        let ends = if nl >= 2 { between(ns, ay) } else { spread(ns, ay) };
        for y in ends {
            holes.push([ax, y]);
            holes.push([-ax, y]);
        }
        if !holes.is_empty() {
            if band < hole_d + 2.0 * MIN_WALL - 1e-9 {
                return refuse(
                    "border",
                    format!("des trous de {} mm demandent un bord de {} mm au moins", n(hole_d), n(hole_d + 2.0 * MIN_WALL)),
                    format!("holes of {} mm need a band of {} mm at least", n(hole_d), n(hole_d + 2.0 * MIN_WALL)),
                );
            }
            for q in &holes {
                if rect_distance(*q, hx, hy, r) > -(rh + MIN_WALL) + 1e-9 || -rect_distance(*q, ix, iy, ir) > -(rh + MIN_WALL) + 1e-9 {
                    return refuse(
                        "corner",
                        "un trou de coin sort de l'arrondi : diminuez le rayon des coins, ou mettez moins de 2 trous sur les côtés de la longueur".into(),
                        "a corner hole runs out of the rounded corner: lower the corner radius, or put fewer than 2 holes on the length sides".into(),
                    );
                }
            }
            if let Some(key) = crowded(&holes, hole_d, nl, ns) {
                return refuse(key, "des trous se touchent : mettez-en moins".into(), "some holes touch: use fewer".into());
            }
        }
        return Ok(Plan { lang: l, shape: Shape::Rect { hx, hy, r, band }, thickness, hole_d, holes });
    }
    let (ro, ri) = (p.num("outer_d") / 2.0, p.num("inner_d") / 2.0);
    if ri > ro - MIN_WALL + 1e-9 {
        let most = 2.0 * (ro - MIN_WALL);
        return refuse("inner_d", format!("le diamètre intérieur fait {} mm au plus", n(most)), format!("the inside diameter is {} mm at most", n(most)));
    }
    let count = p.int("holes");
    let mut holes = Vec::new();
    if count > 0 {
        let rp = p.num("pcd") / 2.0;
        let (low, high) = (ri + MIN_WALL + rh, ro - MIN_WALL - rh);
        if low > high + 1e-9 {
            return refuse(
                "screw",
                format!("des trous de {} mm ne tiennent pas entre les deux diamètres", n(hole_d)),
                format!("holes of {} mm do not fit between the two diameters", n(hole_d)),
            );
        }
        if rp < low - 1e-9 || rp > high + 1e-9 {
            return refuse(
                "pcd",
                format!("le cercle de perçage doit faire de {} à {} mm", n(2.0 * low), n(2.0 * high)),
                format!("the bolt circle must be {} to {} mm", n(2.0 * low), n(2.0 * high)),
            );
        }
        holes = (0..count).map(|i| {
            let a = TAU * i as f64 / count as f64;
            [rp * a.cos(), rp * a.sin()]
        }).collect();
        if count >= 2 && 2.0 * rp * (PI / count as f64).sin() < hole_d + MIN_WALL - 1e-9 {
            return refuse("holes", "des trous se touchent : mettez-en moins".into(), "some holes touch: use fewer".into());
        }
    }
    Ok(Plan { lang: l, shape: Shape::Round { ro, ri }, thickness, hole_d, holes })
}

/// Le réglage qui met des trous trop près l'un de l'autre, s'il y en a.
fn crowded(holes: &[[f64; 2]], d: f64, nl: u32, ns: u32) -> Option<&'static str> {    for (i, a) in holes.iter().enumerate() {
        for b in &holes[i + 1..] {
            if (a[0] - b[0]).hypot(a[1] - b[1]) < d + MIN_WALL - 1e-9 {
                // Deux trous sur un même côté de la largeur : la faute aux trous de ce côté.
                let width_side = (a[0] - b[0]).abs() < 1e-9 && ns > 0;
                return Some(if width_side || nl == 0 { "holes_short" } else { "holes_long" });
            }
        }
    }
    None
}

/// Le nom du joint : ses dimensions.
pub fn name(plan: &Plan) -> String {
    let n = |x: f64| Lang::En.n(x);
    let stem = plan.lang.t("Joint plat", "Flat gasket");
    match plan.shape {
        Shape::Round { ro, ri } if ri > 0.0 => format!("{stem} Ø{} x {}", n(2.0 * ro), n(2.0 * ri)),
        Shape::Round { ro, .. } => format!("{stem} Ø{}", n(2.0 * ro)),
        Shape::Rect { hx, hy, .. } => format!("{stem} {} x {}", n(2.0 * hx), n(2.0 * hy)),
    }
}

/// Construit le joint dans la langue que nomment les valeurs.
pub fn build(host: &mut dyn Host, values: &Value) -> Result<Value, Failure> {
    let plan = SPEC.check(values)?;
    let l = plan.lang;
    let stem = name(&plan);
    let e = plan.thickness;
    let mut run = Run::start_in_design(host, &[stem.clone()], "XY")?;
    let (_, part) = run.part(&stem)?;
    let (outer, mut cut): (Outline, Outline) = match plan.shape {
        Shape::Round { ro, ri } => (vec![circle([0.0, 0.0], ro)], if ri > 0.0 { vec![circle([0.0, 0.0], ri)] } else { vec![] }),
        Shape::Rect { hx, hy, r, .. } => {
            let (ix, iy, ir) = plan.inner().unwrap_or_default();
            (rounded_rect(hx, hy, r), rounded_rect(ix, iy, ir))
        }
    };
    extrude(&mut run, &part, l.t("contour", "outline"), 0.0, &outer, e, Op::New)?;
    cut.extend(plan.holes.iter().map(|q| circle(*q, plan.hole_d / 2.0)));
    if !cut.is_empty() {
        extrude(&mut run, &part, l.t("trous", "holes"), -0.5, &cut, e + 1.0, Op::Cut)?;
    }
    let mut out = json!({
        "gasket": stem,
        "thickness_mm": round(e),
        "holes": plan.holes.len(),
        "area_mm2": round(plan.area()),
    });
    if !plan.holes.is_empty() {
        out["hole_diameter_mm"] = json!(round(plan.hole_d));
    }
    match plan.shape {
        Shape::Round { ro, ri } => {
            out["outside_diameter_mm"] = json!(round(2.0 * ro));
            out["inside_diameter_mm"] = json!(round(2.0 * ri));
        }
        Shape::Rect { hx, hy, band, .. } => {
            out["length_mm"] = json!(round(2.0 * hx));
            out["width_mm"] = json!(round(2.0 * hy));
            out["band_mm"] = json!(round(band));
        }
    }
    run.finish(&mut out)?;
    Ok(out)
}

/// Rien à dire sous un réglage quand le joint est possible.
pub fn note(_: &Plan, _: Lang) -> Vec<(&'static str, Value)> {
    vec![]
}
