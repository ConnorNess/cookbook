use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Step {
    pub step: String,
    #[serde(default)]
    pub notes: Option<String>,
}