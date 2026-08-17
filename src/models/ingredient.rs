use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Ingredient {
    pub name: String,
    pub amount: String,
}