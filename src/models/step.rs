use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq, Clone)]
pub struct Step {
    pub step: String,
    #[serde(default)]
    pub notes: Option<String>,
}
