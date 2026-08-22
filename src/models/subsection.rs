use serde::Deserialize;

use super::Ingredient;

#[derive(Debug, Deserialize, PartialEq, Clone)]
pub struct Subsection {
    pub name: String,
    pub subsection: Vec<Ingredient>,
}
