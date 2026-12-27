use std::{env, error::Error, fs};
use wit_component::ComponentEncoder;

fn main() -> Result<(), Box<dyn Error>> {
    for name in env::args().skip(1) {
        let module = fs::read(format!(
            "guests/target/wasm32-unknown-unknown/release/{name}.wasm"
        ))?;
        let bytes = ComponentEncoder::default()
            .module(&module)?
            .validate(true)
            .encode()?;
        let wit_component::DecodedWasm::Component(resolve, world) = wit_component::decode(&bytes)?
        else {
            return Err("expected a component".into());
        };
        if !resolve.worlds[world].imports.is_empty() {
            return Err(format!("{name}: expected an import-free component").into());
        }
        fs::write(format!("{name}.wasm"), bytes)?;
    }
    Ok(())
}
