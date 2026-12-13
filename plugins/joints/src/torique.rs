//! L'entrée « Joint torique / O-ring » : l'anneau, à section ronde ou carrée, posé à plat
//! (z = 0 à la section), et les cotes de la gorge qui le reçoit, selon son usage.
//!
//! Les cotes de la gorge sont des cotes de départ courantes : un joint écrasé à plat l'est de
//! 25 % (profondeur 0,75 × section), un joint radial de 20 % (0,8 × section), étiré de 2 % sur
//! son axe ; la gorge est remplie aux trois quarts environ (largeur 1,35 × section pour une
//! section ronde, 1,55 × pour une carrée, qui a plus de matière).

use crate::formulaire::{round, Spec};
use crate::forme::{circle, extrude, Op};
use crate::langue::Lang;
use crate::{Failure, Host};
use omicore::model::Run;
use omicore::schema::{above, choice, num, opt, Field, Opt, Params};
use omicore::sketch::{Plane, Sketch};
use serde_json::{json, Value};
use std::f64::consts::PI;

pub const FACE_DEPTH: f64 = 0.75;
pub const RADIAL_DEPTH: f64 = 0.8;
pub const STRETCH: f64 = 1.02;

const SECTIONS_FR: [Opt; 2] = [
    opt("round", "Ronde").image("pictures/section-ronde.png").tip("Un joint torique classique."),
    opt("square", "Carrée").image("pictures/section-carree.png").tip("Un joint à section carrée : il s'imprime bien mieux en TPU."),
];

const SECTIONS_EN: [Opt; 2] = [
    opt("round", "Round").image("pictures/section-ronde.png").tip("A classic O-ring."),
    opt("square", "Square").image("pictures/section-carree.png").tip("A square-section ring: it prints much better in TPU."),
];

const USES_FR: [Opt; 3] = [
    opt("face", "Écrasé à plat").image("pictures/gorge-plat.png").tip("Entre deux faces : un couvercle, une bride. La gorge est creusée dans une face."),
    opt("shaft", "Sur un axe").image("pictures/gorge-axe.png").tip("La gorge est creusée dans l'axe, le joint frotte dans l'alésage."),
    opt("bore", "Dans un alésage").image("pictures/gorge-alesage.png").tip("La gorge est creusée dans l'alésage, le joint frotte sur l'axe."),
];

const USES_EN: [Opt; 3] = [
    opt("face", "Squeezed flat").image("pictures/gorge-plat.png").tip("Between two faces: a lid, a flange. The groove is cut in one face."),
    opt("shaft", "On a shaft").image("pictures/gorge-axe.png").tip("The groove is cut in the shaft, the ring rubs in the bore."),
    opt("bore", "In a bore").image("pictures/gorge-alesage.png").tip("The groove is cut in the bore, the ring rubs on the shaft."),
];

pub fn fields(l: Lang) -> Vec<Field> {
    let k = |key: &'static str| l.k(key);
    let t = |fr: &'static str, en: &'static str| l.t(fr, en);
    vec![
        choice(k("section"), t("Section", "Section"), "round", if l == Lang::Fr { &SECTIONS_FR } else { &SECTIONS_EN }).section(t("Joint", "Ring")),
        above(k("inner_d"), t("Diamètre intérieur (mm)", "Inside diameter (mm)"), 40.0, 0.0, 2000.0),
        num(k("cs"), t("Épaisseur du cordon (mm)", "Cord thickness (mm)"), 3.0, 1.0, 50.0)
            .help(t("Le diamètre de la section ronde, ou le côté de la section carrée, en mm.", "The round section's diameter, or the square section's side, in mm.")),
        choice(k("usage"), t("Usage", "Use"), "face", if l == Lang::Fr { &USES_FR } else { &USES_EN })
            .help(t(
                "Où le joint travaille : il donne les cotes de la gorge, affichées ici sous les lettres du dessin.",
                "Where the ring works: it sets the groove's sizes, shown here under the drawing's letters.",
            ))
            .section(t("Gorge", "Groove")),
    ]
}

pub const SPEC: Spec<Plan> = Spec {
    name: "torique",
    title: "Joint torique / O-ring",
    ribbon: "Joint torique / O-ring",
    icon: "icons/torique.svg",
    fields,
    plan,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Use {
    Face,
    Shaft,
    Bore,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub lang: Lang,
    pub square: bool,
    /// Le rayon intérieur et l'épaisseur du cordon.
    pub ri: f64,
    pub cs: f64,
    pub usage: Use,
}

/// Les cotes de la gorge, en mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Groove {
    pub depth: f64,
    pub width: f64,
    /// Écrasé à plat : les diamètres intérieur et extérieur de la gorge. Sur un axe : le fond de
    /// gorge et l'alésage. Dans un alésage : l'axe et le fond de gorge.
    pub d1: f64,
    pub d2: f64,
}

impl Plan {
    pub fn groove(&self) -> Groove {
        let cs = self.cs;
        let width = cs * if self.square { 1.55 } else { 1.35 };
        let id = 2.0 * self.ri;
        match self.usage {
            Use::Face => Groove { depth: FACE_DEPTH * cs, width, d1: id, d2: id + 2.0 * width },
            Use::Shaft => {
                let bottom = id * STRETCH;
                Groove { depth: RADIAL_DEPTH * cs, width, d1: bottom, d2: bottom + 2.0 * RADIAL_DEPTH * cs }
            }
            Use::Bore => {
                let shaft = id * STRETCH;
                Groove { depth: RADIAL_DEPTH * cs, width, d1: shaft, d2: shaft + 2.0 * RADIAL_DEPTH * cs }
            }
        }
    }

    /// Le volume de l'anneau.
    pub fn volume(&self) -> f64 {
        let cs = self.cs;
        if self.square {
            PI * ((self.ri + cs).powi(2) - self.ri.powi(2)) * cs
        } else {
            2.0 * PI * (self.ri + cs / 2.0) * PI * cs * cs / 4.0
        }
    }
}

pub fn plan(p: &Params, l: Lang) -> Result<Plan, Failure> {
    let usage = match p.choice("usage") {
        "shaft" => Use::Shaft,
        "bore" => Use::Bore,
        _ => Use::Face,
    };
    Ok(Plan { lang: l, square: p.choice("section") == "square", ri: p.num("inner_d") / 2.0, cs: p.num("cs"), usage })
}

/// Les cotes de la gorge en une ligne qui se lit sans le dessin, chacune nommée, avec sa lettre
/// du dessin de l'usage (pictures/gorge-*.png), et l'écrasement du joint, dans la langue `l`.
///
/// SolidCraft 0.62 n'affiche le dessin d'une option que dans la liste ouverte, et refuse une
/// réponse qui change le titre des options : les valeurs restent sous le choix.
pub fn groove_text(plan: &Plan, l: Lang) -> String {
    let g = plan.groove();
    let n = |x: f64| l.n(x);
    let squeeze = if plan.usage == Use::Face { 25 } else { 20 };
    let (d1, d2) = match (plan.usage, l) {
        (Use::Face, Lang::Fr) => (format!("Ø intérieur de la gorge D = {}", n(g.d1)), None),
        (Use::Face, Lang::En) => (format!("groove inside Ø D = {}", n(g.d1)), None),
        (Use::Shaft, Lang::Fr) => (format!("fond de gorge F = Ø {}", n(g.d1)), Some(format!("alésage B = Ø {}", n(g.d2)))),
        (Use::Shaft, Lang::En) => (format!("groove bottom F = Ø {}", n(g.d1)), Some(format!("bore B = Ø {}", n(g.d2)))),
        (Use::Bore, Lang::Fr) => (format!("axe A = Ø {}", n(g.d1)), Some(format!("fond de gorge F = Ø {}", n(g.d2)))),
        (Use::Bore, Lang::En) => (format!("shaft A = Ø {}", n(g.d1)), Some(format!("groove bottom F = Ø {}", n(g.d2)))),
    };
    let diameters = match d2 {
        Some(d2) => format!("{d1} · {d2}"),
        None => d1,
    };
    let rest = match l {
        Lang::Fr => format!("largeur L = {} · profondeur P = {} mm (joint écrasé de {squeeze} %)", n(g.width), n(g.depth)),
        Lang::En => format!("width L = {} · depth P = {} mm (ring squeezed by {squeeze} %)", n(g.width), n(g.depth)),
    };
    let text = format!("{diameters} · {rest}");
    let mut c = text.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// Sous l'usage, dans la fenêtre : les cotes de la gorge.
pub fn note(plan: &Plan, l: Lang) -> Vec<(&'static str, Value)> {
    vec![("usage", json!({"hint": groove_text(plan, l)}))]
}

pub fn name(plan: &Plan) -> String {
    let n = |x: f64| Lang::En.n(x);
    let stem = match (plan.square, plan.lang) {
        (false, Lang::Fr) => "Joint torique",
        (false, Lang::En) => "O-ring",
        (true, Lang::Fr) => "Joint carré",
        (true, Lang::En) => "Square ring",
    };
    format!("{stem} {} x {}", n(2.0 * plan.ri), n(plan.cs))
}

pub fn build(host: &mut dyn Host, values: &Value) -> Result<Value, Failure> {
    let plan = SPEC.check(values)?;
    let l = plan.lang;
    let stem = name(&plan);
    let (ri, cs) = (plan.ri, plan.cs);
    let mut run = Run::start_in_design(host, &[stem.clone()], "XY")?;
    let (_, part) = run.part(&stem)?;
    if plan.square {
        extrude(&mut run, &part, l.t("anneau", "ring"), 0.0, &vec![circle([0.0, 0.0], ri + cs), circle([0.0, 0.0], ri)], cs, Op::New)?;
    } else {
        // La section, dans le plan XZ, tournée autour de l'axe Z.
        let section = vec![circle([ri + cs / 2.0, cs / 2.0], cs / 2.0)];
        let sketch = run.sketch(&Sketch::of(format!("{part} {} 0", l.t("section", "section")), Plane::Axial, &section))?;
        let origin = run.world([0.0, 0.0, 0.0]);
        run.feature(
            "solid.revolve",
            json!({"sketch": sketch, "axis": {"origin": origin, "dir": [0.0, 0.0, 1.0]}, "operation": "new", "body_name": part, "name": format!("{part} {}", l.t("anneau", "ring"))}),
        )?;
    }
    let g = plan.groove();
    let mut out = json!({
        "gasket": stem,
        "inside_diameter_mm": round(2.0 * ri),
        "outside_diameter_mm": round(2.0 * (ri + cs)),
        "cord_mm": round(cs),
        "groove": {"depth_mm": round(g.depth), "width_mm": round(g.width)},
        "groove_note": groove_text(&plan, l),
    });
    match plan.usage {
        Use::Face => {
            out["groove"]["inside_diameter_mm"] = json!(round(g.d1));
            out["groove"]["outside_diameter_mm"] = json!(round(g.d2));
        }
        Use::Shaft => {
            out["groove"]["bottom_diameter_mm"] = json!(round(g.d1));
            out["groove"]["bore_diameter_mm"] = json!(round(g.d2));
        }
        Use::Bore => {
            out["groove"]["shaft_diameter_mm"] = json!(round(g.d1));
            out["groove"]["bottom_diameter_mm"] = json!(round(g.d2));
        }
    }
    run.finish(&mut out)?;
    Ok(out)
}
