//! Generates catalog builders used by the integration tests.

use std::error::Error;

const BASIC_CATALOG: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../packages/a2ui-svelte-basic/catalog.json"
);

fn main() -> Result<(), Box<dyn Error>> {
    let catalogs = [sdui_codegen::Catalog::new("basic", BASIC_CATALOG)];
    sdui_codegen::generate(&catalogs)
}
