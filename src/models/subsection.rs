use serde::Deserialize;

use super::Ingredient;

#[derive(Debug, Deserialize, Clone)]
pub struct Subsection {
    pub heading: String,
    pub ingredients: Vec<Ingredient>,
}