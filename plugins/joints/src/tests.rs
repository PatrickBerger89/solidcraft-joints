//! Les commandes envoyées, vérifiées avec le faux hôte d'omicore, les refus dans chaque langue,
//! la réponse au dialogue.

use super::*;
use omicore::edit;
use omicore::fake::Plugin;
use serde_json::{json, Value};
use std::collections::HashMap;

pub(crate) struct Joints;

impl Plugin for Joints {
    const COMMANDS: &'static [&'static str] = &OWN;
}

type Fake = omicore::fake::Fake<Joints>;

#[derive(Default)]
struct Memory(HashMap<String, Value>);

impl Prefs for Memory {
    fn get(&mut self, key: &str) -> Option<Value> {
        self.0.get(key).cloned()
    }
    fn set(&mut self, key: &str, value: Value) {
        self.0.insert(key.to_owned(), value);
    }
}

fn built(entry: &str, params: Value) -> (Fake, Value) {
    let mut h = Fake::default();
    let out = execute(&mut h, &mut Memory::default(), entry, &params).unwrap_or_else(|e| panic!("{params}: {e:?}"));
    (h, out)
}

/// Le réglage qu'un refus nomme et sa raison, après avoir vérifié que rien n'a touché au dessin.
fn refused(entry: &str, params: Value) -> (&'static str, String) {
    let mut h = Fake::default();
    match execute(&mut h, &mut Memory::default(), entry, &params) {
        Err(Failure::Input(field, why)) => {
            let changed: Vec<&str> = h.names().into_iter().filter(|c| !edit::READS.contains(c) && !c.starts_with("storage.get")).collect();
            assert!(changed.is_empty(), "{params} : refus après {changed:?}");
            (field, why)
        }
        other => panic!("{params}: {other:?}"),
    }
}

fn named(h: &Fake, command: &str) -> Vec<String> {
    h.calls.iter().filter(|(c, _)| c == command).map(|(_, a)| a["name"].as_str().unwrap_or("").to_owned()).collect()
}

#[test]
fn manifeste() {
    let mut sorted = OWN.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, OWN.to_vec());
    let json: Value = serde_json::from_str(&plugin_json()).unwrap();
    assert_eq!(json["updates"], serde_json::json!({"github": "PatrickBerger89/solidcraft-joints"}));
    assert!(json["capabilities"].as_array().unwrap().contains(&json!("user-storage@0.1")));
    let names: Vec<&str> = json["runtime"]["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["plat", "torique"]);
    assert!(!plugin_json().contains("icons/edit.svg"), "pas de bouton Modifier");
}

#[test]
fn plat_rond_par_defaut() {
    let (h, out) = built("plat", json!({}));
    assert_eq!(h.bodies().len(), 1, "{:?}", h.bodies());
    assert_eq!(out["gasket"], "Joint plat Ø80 x 50");
    assert_eq!(out["holes"], 4);
    assert_eq!(out["hole_diameter_mm"], 5.4);
    let names = named(&h, "solid.extrude");
    assert!(names.len() == 2 && names[0].ends_with("contour") && names[1].ends_with("trous"), "{names:?}");
    // Plein et sans trous : une seule extrusion.
    let (h, out) = built("plat", json!({"inner_d": 0, "holes": 0}));
    assert_eq!(out["gasket"], "Joint plat Ø80");
    assert_eq!(named(&h, "solid.extrude").len(), 1);
}

#[test]
fn plat_rectangulaire() {
    let (h, out) = built("plat", json!({"lang": "en", "shape_en": "rect"}));
    assert_eq!(h.bodies().len(), 1);
    assert_eq!(out["gasket"], "Flat gasket 100 x 60");
    assert_eq!(out["holes"], 4);
    let (_, out) = built("plat", json!({"shape": "rect", "holes_long": 3, "holes_short": 1}));
    assert_eq!(out["holes"], 8);
    let (_, out) = built("plat", json!({"shape": "rect", "holes_long": 0, "holes_short": 0, "corner": 0}));
    assert_eq!(out["holes"], 0);
}

#[test]
fn refus_du_joint_plat() {
    let (k, why) = refused("plat", json!({"inner_d": 79.5}));
    assert_eq!(k, "inner_d");
    assert!(why.contains("78 mm au plus"), "{why}");
    let (k, why) = refused("plat", json!({"pcd": 75}));
    assert_eq!(k, "pcd");
    assert!(why.contains("57,4 à 72,6 mm"), "{why}");
    let (k, _) = refused("plat", json!({"holes": 40}));
    assert_eq!(k, "holes");
    let (k, why) = refused("plat", json!({"lang": "en", "shape_en": "rect", "corner_en": 40}));
    assert_eq!(k, "corner_en");
    assert!(why.contains("30 mm at most"), "{why}");
    let (k, _) = refused("plat", json!({"shape": "rect", "border": 30}));
    assert_eq!(k, "border");
    let (k, why) = refused("plat", json!({"shape": "rect", "border": 6}));
    assert_eq!(k, "border");
    assert!(why.contains("7,4 mm au moins"), "{why}");
    let (k, _) = refused("plat", json!({"shape": "rect", "corner": 20}));
    assert_eq!(k, "corner");
    let (k, _) = refused("plat", json!({"shape": "rect", "holes_long": 30}));
    assert_eq!(k, "holes_long");
    let (k, _) = refused("plat", json!({"shape": "rect", "holes_short": 9}));
    assert_eq!(k, "holes_short");
    let (k, why) = refused("plat", json!({"outer_d": -3}));
    assert_eq!(k, "outer_d");
    assert!(why.contains("plus de"), "{why}");
}

#[test]
fn joint_torique() {
    let (h, out) = built("torique", json!({}));
    assert_eq!(h.bodies().len(), 1);
    assert_eq!(out["gasket"], "Joint torique 40 x 3");
    assert_eq!(named(&h, "solid.revolve").len(), 1);
    assert_eq!(out["groove"]["depth_mm"], 2.25);
    assert_eq!(out["groove"]["width_mm"], 4.05);
    assert_eq!(out["groove"]["outside_diameter_mm"], 48.1);
    let (h, out) = built("torique", json!({"lang": "en", "section_en": "square", "usage_en": "shaft"}));
    assert_eq!(out["gasket"], "Square ring 40 x 3");
    assert_eq!(named(&h, "solid.extrude").len(), 1);
    assert_eq!(out["groove"]["bottom_diameter_mm"], 40.8);
    assert_eq!(out["groove"]["bore_diameter_mm"], 45.6);
    assert_eq!(out["groove"]["width_mm"], 4.65);
    assert_eq!(out["groove_note"], "Groove bottom F = Ø 40.8, bore B = Ø 45.6, width L = 4.65, depth P = 2.4 mm (ring squeezed by 20 %)");
    let (_, out) = built("torique", json!({"usage": "bore"}));
    assert_eq!(out["groove_note"], "Axe A = Ø 40,8, fond de gorge F = Ø 45,6, largeur L = 4,05, profondeur P = 2,4 mm (joint écrasé de 20 %)");
    assert_eq!(out["groove"]["shaft_diameter_mm"], 40.8);
    assert_eq!(out["groove"]["bottom_diameter_mm"], 45.6);
    let (k, _) = refused("torique", json!({"cs": 0.5}));
    assert_eq!(k, "cs");
}

#[test]
fn dialogue() {
    let mut h = Fake::default();
    let mut m = Memory::default();
    // Les cotes de la gorge s'affichent sous l'usage, dans chaque langue.
    let out = update_fields(&mut h, &mut m, "torique", &json!({"lang": "fr", "cs": 4})).unwrap();
    assert_eq!(out["cs_en"]["value"], 4);
    assert!(out["usage"]["hint"].as_str().unwrap() == "Ø intérieur de la gorge D = 40, largeur L = 5,4, profondeur P = 3 mm (joint écrasé de 25 %)", "{out}");
    assert!(out["usage_en"]["hint"].as_str().unwrap() == "Groove inside Ø D = 40, width L = 5.4, depth P = 3 mm (ring squeezed by 25 %)", "{out}");
    // SolidCraft refuse un changement des titres des options : il n'y en a pas.
    assert!(out["usage"].get("choices").is_none(), "{out}");
    // Un refus s'affiche sous son champ.
    let out = update_fields(&mut h, &mut m, "plat", &json!({"lang": "fr", "pcd": 75})).unwrap();
    assert!(out["pcd"]["hint"].as_str().unwrap().contains("cercle de perçage"), "{out}");
    // La dernière langue employée est retenue.
    execute(&mut h, &mut m, "plat", &json!({"lang": "en"})).unwrap();
    let out = update_fields(&mut h, &mut m, "torique", &json!({})).unwrap();
    assert_eq!(out["lang"]["default"], "en");
}
