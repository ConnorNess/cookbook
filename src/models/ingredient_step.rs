use serde::Deserialize;

use super::Ingredient;
use super::Subsection;

#[derive(Debug, Deserialize, PartialEq, Clone)]
#[serde(untagged)]
pub enum IngredientStep {
    Single(Ingredient),
    Group(Subsection),
}
