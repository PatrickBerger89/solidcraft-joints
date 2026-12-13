//! Joints / Gaskets, un plugin SolidCraft : des joints à imprimer en TPU. Un joint plat, rond ou
//! rectangulaire, avec ou sans trous de vis ([`plat`]) ; un joint torique, à section ronde ou
//! carrée, avec les cotes de la gorge qui le reçoit ([`torique`]).
//!
//! La fenêtre est en français ou en anglais, au choix en haut ([`langue`]) ; le plugin retient la
//! dernière langue employée dans le réglage par utilisateur de SolidCraft (`user-storage@0.1`).
//! Un joint se modifie après coup (« Modifier un joint ») : sa fenêtre se rouvre avec ses
//! réglages, et le joint change sur place (l'édition d'omicore).

pub mod formulaire;
pub mod forme;
pub mod langue;
pub mod plat;
pub mod torique;

use langue::{Lang, LANG};
pub use omicore::{Failure, Host};
use omicore::edit::Edit;
use serde_json::{json, Value};

/// Les commandes SolidCraft que le plugin appelle, celles de l'édition comprises : la liste
/// `runtime.commands` du manifeste, triée. SolidCraft refuse toutes les autres.
pub const COMMANDS: [&str; 25] = [
    "body.rename",
    "browser.visibility",
    "component.activate",
    "component.create",
    "component.delete",
    "component.list",
    "component.rename",
    "document.inspect",
    "joint.delete",
    "joint.drive",
    "joint.list",
    "model.faces",
    "occurrence.move",
    "plugin.preview",
    "sketch.redefine",
    "sketch.replace",
    "solid.extrude",
    "solid.revolve",
    "storage.patch",
    "timeline.add",
    "timeline.delete",
    "timeline.redefine",
    "timeline.rename",
    "timeline.roll_to",
    "timeline.roll_to_end",
];

/// Les commandes de la construction elle-même.
pub const OWN: [&str; 10] = ["browser.visibility", "component.activate", "component.create", "component.list", "document.inspect", "occurrence.move", "plugin.preview", "solid.extrude", "solid.revolve", "timeline.add"];

pub const META: omicore::manifest::Meta = omicore::manifest::Meta {
    id: "joints",
    name: "Joints / Gaskets",
    version: env!("CARGO_PKG_VERSION"),
    description: "Joints plats et joints toriques à imprimer en TPU, avec les cotes de leur gorge. / Printable flat gaskets and O-rings for TPU, with their groove sizes.",
    min_host_version: "0.51.0",
    updates: "",
    group_icon,
};

fn group_icon(_: &str) -> &'static str {
    "icons/plat.svg"
}

/// L'adresse du mode d'emploi, et sa partie sur la modification d'un joint.
pub const README: &str = "https://github.com/PatrickBerger89/solidcraft-joints";

fn forms() -> Vec<omicore::schema::Entry> {
    vec![plat::SPEC.entry(), torique::SPEC.entry()]
}

fn run(host: &mut dyn Host, entry: &str, params: &Value) -> Result<Value, Failure> {
    match entry {
        "plat" => plat::build(host, params),
        "torique" => torique::build(host, params),
        _ => Err(Failure::Input("entry", "entrée inconnue / unknown entry".into())),
    }
}

/// Les joints restent modifiables : l'entrée `edit` rouvre la fenêtre d'un joint choisi.
pub const EDIT: Edit = Edit::new(&META, &["plat", "torique"], forms, run).naming(
    "gasket",
    "Modifier un joint / Edit a gasket",
    "gasket",
    "Joint / Gasket",
    "Le joint à changer : choisissez-le ou l'une de ses faces, sa fenêtre s'ouvre avec ses réglages. / The gasket to change: pick it or one of its faces, and its window opens with its settings.",
    "modifier-un-joint",
);

/// Les réglages que le plugin garde pour l'utilisateur, hors des dessins : la langue.
pub trait Prefs {
    fn get(&mut self, key: &str) -> Option<Value>;
    fn set(&mut self, key: &str, value: Value);
}

/// Le `plugin.json` du plugin : sans dépôt de mises à jour, avec le réglage par utilisateur et le
/// lien de l'entrée `edit` vers ce mode d'emploi.
pub fn plugin_json() -> String {
    let text = EDIT.manifest(&OWN, true);
    let text = text.replace(&format!("https://github.com/omigamedev/{}#", META.id), &format!("{README}#"));
    let mut json: Value = serde_json::from_str(&text).expect("manifeste JSON");
    if let Some(map) = json.as_object_mut() {
        map.shift_remove("updates");
        if let Some(caps) = map.get_mut("capabilities").and_then(Value::as_array_mut) {
            caps.push(Value::from("user-storage@0.1"));
        }
    }
    serde_json::to_string_pretty(&json).expect("manifeste JSON") + "
"
}

/// Lance l'entrée `entry`. Un nouveau joint retient la langue de sa fenêtre.
pub fn execute(host: &mut dyn Host, prefs: &mut dyn Prefs, entry: &str, params: &Value) -> Result<Value, Failure> {
    if (entry == "plat" || entry == "torique") && params.get(LANG).is_some() {
        prefs.set(LANG, json!(Lang::of(params).code()));
    }
    // L'édition contrôle les bornes avant la construction : son refus, en anglais, est dit dans
    // la langue de la fenêtre.
    let l = Lang::of(params);
    EDIT.execute(host, entry, params).map_err(|e| match e {
        Failure::Input(key, why) => Failure::Input(key, l.bounds(&why)),
        other => other,
    })
}

fn inner_hook(_: &mut dyn Host, entry: &str, values: &Value) -> Result<Value, Failure> {
    Ok(match entry {
        "plat" => plat::SPEC.hook(values, plat::note),
        "torique" => torique::SPEC.hook(values, torique::note),
        _ => json!({}),
    })
}

/// La réponse au dialogue pour l'entrée `entry` : la langue s'ouvre sur la dernière employée,
/// sauf pour un joint qu'on modifie, qui garde la sienne.
pub fn update_fields(host: &mut dyn Host, prefs: &mut dyn Prefs, entry: &str, values: &Value) -> Result<Value, Failure> {
    let mut out = EDIT.hook(host, entry, values, inner_hook)?;
    if entry == "plat" || entry == "torique" {
        if let Some(map) = out.as_object_mut() {
            if !map.contains_key(LANG) {
                let remembered = Lang::named(prefs.get(LANG).as_ref().and_then(Value::as_str));
                map.insert(LANG.into(), json!({"default": remembered.code()}));
            }
        }
    }
    Ok(out)
}

/// Le composant WebAssembly (monde `command-dialog-plugin`), sur le modèle de la macro
/// `command_plugin!` d'omicore (licence MIT), avec en plus le réglage par utilisateur.
#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ world: "command-dialog-plugin", path: "../../wit" });

    use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};
    use craft::plugin::{commands, control, forms, log, storage, user_storage};
    use omicore::{Failure, Host};
    use serde_json::Value;

    struct Wasm;
    impl Host for Wasm {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
            match commands::run(command, &args.to_string()) {
                Ok(_) if omicore::UNREAD.contains(&command) => Ok(Value::Null),
                Ok(text) => Ok(serde_json::from_str(&text).unwrap_or(Value::Null)),
                Err(e) => Err(Failure::Command(command.to_string(), format!("{e:?}"))),
            }
        }
        fn progress(&mut self, fraction: f32, message: &str) {
            control::progress(fraction, message);
        }
        fn cancelled(&mut self) -> bool {
            control::cancelled()
        }
        fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure> {
            forms::open(entry, &params.to_string()).map_err(|e| Failure::Command("forms.open".into(), format!("{e:?}")))
        }
        fn log(&mut self, level: omicore::Level, message: &str) {
            let level = match level {
                omicore::Level::Info => log::Level::Info,
                omicore::Level::Warn => log::Level::Warn,
                omicore::Level::Error => log::Level::Error,
            };
            log::log(level, message);
        }
        fn read_data(&mut self, offset: u64, len: u32) -> Result<Vec<u8>, Failure> {
            storage::get_document(None, offset, len).map_err(|e| Failure::Command("storage.get-document".into(), format!("{e:?}")))
        }
    }

    /// Le réglage par utilisateur : une erreur de lecture ou d'écriture laisse la langue par
    /// défaut, sans empêcher de construire.
    struct User;
    impl crate::Prefs for User {
        fn get(&mut self, key: &str) -> Option<Value> {
            user_storage::get(key).ok().flatten().and_then(|text| serde_json::from_str(&text).ok())
        }
        fn set(&mut self, key: &str, value: Value) {
            let _ = user_storage::set(key, &value.to_string());
        }
    }

    fn parse(field: &str, text: &str) -> Result<Value, PluginError> {
        serde_json::from_str(text).map_err(|e| PluginError::InvalidInput(FieldFailure { field: field.into(), reason: e.to_string() }))
    }

    fn reply(result: Result<Value, Failure>) -> Result<String, PluginError> {
        match result {
            Ok(v) => Ok(v.to_string()),
            Err(Failure::Input(field, reason)) => Err(PluginError::InvalidInput(FieldFailure { field: field.into(), reason })),
            Err(Failure::Command(command, reason)) => {
                log::log(log::Level::Error, &format!("{command} failed: {reason}"));
                Err(PluginError::CommandFailed(CommandFailure { command, reason }))
            }
            Err(Failure::Cancelled) => Err(PluginError::Cancelled),
            Err(Failure::Unsupported(reason)) => Err(PluginError::Unsupported(reason)),
        }
    }

    struct Plugin;
    impl exports::craft::plugin::entry::Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            let params = parse("params", &params)?;
            reply(crate::execute(&mut Wasm, &mut User, &entry, &params))
        }
    }

    impl exports::craft::plugin::dialog_provider::Guest for Plugin {
        fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
            let values = parse("values", &values)?;
            reply(crate::update_fields(&mut Wasm, &mut User, &entry, &values))
        }
    }

    export!(Plugin);
}

#[cfg(test)]
mod tests;
