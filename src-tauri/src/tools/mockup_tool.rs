use serde_json::json;

use crate::llm::ToolDef;

pub fn generate_mockup_tool() -> ToolDef {
    ToolDef {
        name: "generate_mockup".to_string(),
        description: "Render a self-contained HTML/CSS wireframe of the proposed UI in the \
            Mockup preview panel. Use plain HTML with an inline <style> block only — no \
            external stylesheets, images, or JavaScript, since none of that will run."
            .to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "title": {"type": "string", "description": "short name for this mockup, e.g. 'Dashboard v1'"},
                "html": {"type": "string", "description": "a complete, self-contained HTML document with an inline <style> block for the wireframe"}
            },
            "required": ["title", "html"]
        }),
    }
}
