use std::{env, fs, io, path::Path};

use sdui::BoxError;

fn main() -> Result<(), BoxError> {
    let check = env::args().skip(1).any(|argument| argument == "--check");
    let expected = sdui_todo::catalog_json()?;
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalog.json");
    if check {
        let current = fs::read_to_string(&output)?;
        if current != expected {
            return Err(io::Error::other(
                "apps/todo/catalog.json is stale. Run pnpm --filter @sdui/todo run generate:catalog.",
            )
            .into());
        }
    } else {
        fs::write(output, expected)?;
    }
    Ok(())
}
