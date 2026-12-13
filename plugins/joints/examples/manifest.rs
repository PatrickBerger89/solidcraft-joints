//! Écrit le plugin.json du plugin : `cargo run --quiet -p joints --example joints-manifest`.

fn main() {
    print!("{}", joints::plugin_json());
}
