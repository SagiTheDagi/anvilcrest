use serde_json::json;

use crate::llm::ToolDef;

pub fn upsert_stack_entry_tool() -> ToolDef {
    ToolDef {
        name: "upsert_stack_entry".to_string(),
        description: "Record or update a confirmed technology/architecture choice for this \
            project's stack, so it shows up in the user's Stack panel."
            .to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "category": {"type": "string", "description": "e.g. language, framework, database, hosting, auth"},
                "label": {"type": "string", "description": "the specific choice, e.g. PostgreSQL"},
                "detail": {"type": "string", "description": "optional short rationale or version note"}
            },
            "required": ["category", "label"]
        }),
    }
}

pub fn advance_stage_tool() -> ToolDef {
    ToolDef {
        name: "advance_stage".to_string(),
        description: "Suggest moving to the next stage of the design process. This only shows \
            the user a dismissible suggestion — it does not change the stage by itself."
            .to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "next_stage": {
                    "type": "string",
                    "enum": ["discovery", "requirements", "stack", "ui_design", "summary"]
                },
                "rationale": {"type": "string"}
            },
            "required": ["next_stage", "rationale"]
        }),
    }
}
