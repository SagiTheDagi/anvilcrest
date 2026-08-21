pub mod prompts;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Discovery,
    Requirements,
    Stack,
    UiDesign,
    Summary,
}

impl Stage {
    pub fn as_str(self) -> &'static str {
        match self {
            Stage::Discovery => "discovery",
            Stage::Requirements => "requirements",
            Stage::Stack => "stack",
            Stage::UiDesign => "ui_design",
            Stage::Summary => "summary",
        }
    }

    pub fn from_str(s: &str) -> Stage {
        match s {
            "requirements" => Stage::Requirements,
            "stack" => Stage::Stack,
            "ui_design" => Stage::UiDesign,
            "summary" => Stage::Summary,
            _ => Stage::Discovery,
        }
    }
}
