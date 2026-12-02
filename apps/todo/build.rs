use std::error::Error;

const BASIC_CATALOG: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../packages/a2ui-svelte-basic/catalog.json"
);
const TODO_CATALOG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/catalog.json");

fn main() -> Result<(), Box<dyn Error>> {
    sdui_codegen::generate(&[
        sdui_codegen::Catalog::new("v1", BASIC_CATALOG),
        sdui_codegen::Catalog::new("todo", TODO_CATALOG),
    ])
}
