//! Les tracés et les extrusions des joints : cercles, rectangles aux coins arrondis, et la
//! distance d'un point au bord d'un rectangle arrondi pour placer les trous.

use crate::formulaire::round4;
use crate::Failure;
use omicore::model::Run;
use omicore::outline::{polygon, Outline, Piece};
use omicore::sketch::{Plane, Sketch};
use serde_json::json;

#[derive(Clone, Copy, PartialEq)]
pub enum Op {
    New,
    Cut,
}

/// Extrude `outline`, tracé à la hauteur `z`, sur `distance` vers le haut : le corps du joint, ou
/// une découpe dans ce corps.
pub fn extrude(run: &mut Run, part: &str, what: &str, z: f64, outline: &Outline, distance: f64, op: Op) -> Result<(), Failure> {
    let sketch = run.sketch(&Sketch::of(format!("{part} {what} 0"), Plane::Across(round4(z)), outline))?;
    let mut args = json!({"sketch": sketch, "distance": round4(distance), "name": format!("{part} {what}")});
    match op {
        Op::New => {
            args["operation"] = json!("new");
            args["body_name"] = json!(part);
        }
        Op::Cut => {
            args["operation"] = json!("cut");
            args["targets"] = json!([run.body()]);
        }
    }
    run.feature("solid.extrude", args)?;
    Ok(())
}

pub fn circle(c: [f64; 2], r: f64) -> Piece {
    Piece::Circle { c: [round4(c[0]), round4(c[1])], r: round4(r) }
}

/// Un rectangle centré sur l'origine, de demi-côtés `hx` et `hy`, aux coins arrondis de rayon
/// `r` (0 pour des coins vifs), parcouru dans le sens inverse des aiguilles d'une montre.
pub fn rounded_rect(hx: f64, hy: f64, r: f64) -> Outline {
    let p = |x: f64, y: f64| [round4(x), round4(y)];
    if r <= 1e-9 {
        return vec![polygon(&[p(-hx, -hy), p(hx, -hy), p(hx, hy), p(-hx, hy)])];
    }
    if (r - hx).abs() < 1e-9 && (r - hy).abs() < 1e-9 {
        return vec![circle([0.0, 0.0], r)];
    }
    let (ax, ay) = (hx - r, hy - r);
    let mut out = Vec::new();
    let line = |a: [f64; 2], b: [f64; 2], out: &mut Outline| {
        if (a[0] - b[0]).abs() > 1e-9 || (a[1] - b[1]).abs() > 1e-9 {
            out.push(Piece::Line(vec![a, b]));
        }
    };
    line(p(-ax, -hy), p(ax, -hy), &mut out);
    out.push(Piece::Arc { c: p(ax, -ay), a: p(ax, -hy), b: p(hx, -ay) });
    line(p(hx, -ay), p(hx, ay), &mut out);
    out.push(Piece::Arc { c: p(ax, ay), a: p(hx, ay), b: p(ax, hy) });
    line(p(ax, hy), p(-ax, hy), &mut out);
    out.push(Piece::Arc { c: p(-ax, ay), a: p(-ax, hy), b: p(-hx, ay) });
    line(p(-hx, ay), p(-hx, -ay), &mut out);
    out.push(Piece::Arc { c: p(-ax, -ay), a: p(-hx, -ay), b: p(-ax, -hy) });
    out
}

/// La distance signée du point `q` au bord du rectangle arrondi (négative dedans).
pub fn rect_distance(q: [f64; 2], hx: f64, hy: f64, r: f64) -> f64 {
    let (dx, dy) = (q[0].abs() - hx + r, q[1].abs() - hy + r);
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    outside + dx.max(dy).min(0.0) - r
}

/// L'aire du rectangle arrondi.
pub fn rect_area(hx: f64, hy: f64, r: f64) -> f64 {
    4.0 * hx * hy - (4.0 - std::f64::consts::PI) * r * r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_au_bord() {
        assert!((rect_distance([0.0, 0.0], 50.0, 30.0, 5.0) + 30.0).abs() < 1e-9);
        assert!((rect_distance([50.0, 0.0], 50.0, 30.0, 5.0)).abs() < 1e-9);
        // Dans le coin arrondi : distance au cercle du coin.
        let d = rect_distance([50.0, 30.0], 50.0, 30.0, 5.0);
        assert!((d - (5.0 * 2f64.sqrt() - 5.0)).abs() < 1e-9, "{d}");
    }

    #[test]
    fn rectangle_arrondi() {
        assert_eq!(rounded_rect(50.0, 30.0, 5.0).len(), 8);
        assert_eq!(rounded_rect(50.0, 30.0, 0.0).len(), 1);
        // Des petits côtés en demi-cercle : pas de segment de longueur nulle.
        assert_eq!(rounded_rect(50.0, 30.0, 30.0).len(), 6);
    }
}
