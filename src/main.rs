use spell_framework::{
    cast_spell,
    layer_properties::{LayerType, WindowConf},
};
use std::error::Error;

slint::include_modules!();
spell_framework::generate_widgets![ReproWindow];

fn main() -> Result<(), Box<dyn Error>> {
    let conf = WindowConf::builder()
        .width(400u32)
        .height(180u32)
        .layer_type(LayerType::Overlay)
        .build()
        .unwrap();

    let ui = ReproWindowSpell::invoke_spell("spell-framework-cursor-repro", conf);
    ui.on_dismissed(|| std::process::exit(0));

    cast_spell!(ui)
}
