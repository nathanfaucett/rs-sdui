use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    sdui_codegen::generate(&[sdui_codegen::Catalog::new(
        "commands",
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/app/command_catalog.json"
        ),
    )])
}
