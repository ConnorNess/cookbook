use serde::Deserialize;

use super::IngredientStep;
use super::Step;

#[derive(Debug, Deserialize, Clone)]
pub struct Recipe {
    pub name: String,
    pub notes: Option<String>,
    pub ingredients: Vec<IngredientStep>,
    pub steps: Vec<Vec<Step>>,
}