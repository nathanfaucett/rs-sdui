use std::error::Error;

const APPLICATION_CATALOG: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../packages/a2ui-svelte-application/catalog.json"
);

const APPLICATION_HOST_CATALOG: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../packages/a2ui-svelte-application-host/catalog.json"
);

fn main() -> Result<(), Box<dyn Error>> {
    sdui_codegen::generate(&[
        sdui_codegen::Catalog::new("app", APPLICATION_CATALOG),
        sdui_codegen::Catalog::new("host", APPLICATION_HOST_CATALOG),
    ])
}
