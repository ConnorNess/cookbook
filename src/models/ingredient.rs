use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq, Clone)]
pub struct Ingredient {
    pub name: String,
    pub amount: String,
}
