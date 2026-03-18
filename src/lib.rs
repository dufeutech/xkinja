use minijinja::Environment;
use serde_json::Value;
use wasm_bindgen::prelude::*;

/// Render a Jinja template with JSON data and optional virtual files for `{% include %}`.
///
/// - `template`: the main template string
/// - `data_json`: JSON string with template context
/// - `files_json`: JSON string with `{ "filename": "content", ... }` for includes
#[wasm_bindgen]
pub fn render(template: &str, data_json: &str, files_json: Option<String>) -> Result<String, JsError> {
    let mut env = Environment::new();

    // Load virtual files so {% include "name" %} works
    if let Some(ref files_str) = files_json {
        let files: std::collections::HashMap<String, String> =
            serde_json::from_str(files_str).map_err(|e| JsError::new(&format!("invalid files JSON: {e}")))?;
        for (name, content) in files {
            env.add_template_owned(name, content)
                .map_err(|e| JsError::new(&format!("template error in include: {e}")))?;
        }
    }

    env.add_template_owned("__main__".to_string(), template.to_string())
        .map_err(|e| JsError::new(&format!("template parse error: {e}")))?;

    let tmpl = env
        .get_template("__main__")
        .map_err(|e| JsError::new(&format!("template error: {e}")))?;

    let data: Value =
        serde_json::from_str(data_json).map_err(|e| JsError::new(&format!("invalid data JSON: {e}")))?;

    let result = tmpl
        .render(data)
        .map_err(|e| JsError::new(&format!("render error: {e}")))?;

    Ok(result)
}
