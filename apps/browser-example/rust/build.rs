use std::error::Error;

const BASIC_CATALOG: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../packages/a2ui-svelte-basic/catalog.json"
);

fn main() -> Result<(), Box<dyn Error>> {
    sdui_codegen::generate(&[sdui_codegen::Catalog::new("v1", BASIC_CATALOG)])
}
