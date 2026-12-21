#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod design_gen;
mod kicad;
mod sexpr;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "importer-plugin" });

    use craft::plugin::types::{FieldFailure, PluginError};
    use craft::plugin::{design, source};
    use exports::craft::plugin::importer::Guest;
    use serde_json::Value;

    use crate::design_gen::{self, ImportOptions};
    use crate::kicad::{self, ExtractError};
    use crate::sexpr;

    struct Importer;

    impl Guest for Importer {
        fn import_file(
            entry: String,
            file: source::FileInfo,
            options: String,
        ) -> Result<String, PluginError> {
            if entry != "import" {
                return Err(invalid("entry", format!("unknown importer entry: {entry}")));
            }
            let opts_json: Value = if options.trim().is_empty() {
                Value::Object(Default::default())
            } else {
                serde_json::from_str(&options).map_err(|e| invalid("options", e.to_string()))?
            };
            let opts = ImportOptions::from_json(&opts_json)
                .map_err(|(field, reason)| invalid(field, reason))?;

            let mut bytes = Vec::with_capacity(file.size.min(16 * 1024 * 1024) as usize);
            while (bytes.len() as u64) < file.size {
                let chunk = source::read("", bytes.len() as u64, 1 << 20)?;
                if chunk.is_empty() {
                    break;
                }
                bytes.extend_from_slice(&chunk);
            }

            let text = String::from_utf8(bytes)
                .map_err(|e| invalid("file", format!("file is not valid UTF-8: {e}")))?;
            let root = sexpr::parse(&text).map_err(|e| invalid("file", e))?;
            let board = kicad::extract(&root).map_err(|e| match e {
                ExtractError::Invalid(reason) => invalid("file", reason),
                ExtractError::Unsupported(reason) => PluginError::Unsupported(reason),
            })?;

            let (made, report) = design_gen::build_design(&board, &opts);
            let encoded = made.to_string();
            for chunk in encoded.as_bytes().chunks(1 << 20) {
                design::write(chunk)?;
            }

            Ok(report.to_string())
        }
    }

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Importer);
}
