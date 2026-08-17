use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
#[serde(untagged)]
pub enum IngredientItem {
    Single(Ingredient),
    Group(Subsection),
}

#[derive(Debug, Deserialize, Clone)]
pub struct Recipe {
    pub name: String,
    pub notes: Option<String>,
    pub ingredients: Vec<IngredientItem>,
    pub steps: Vec<Vec<Step>>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Ingredient {
    pub name: String,
    pub amount: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Step {
    pub step: String,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Subsection {
    pub heading: String,
    pub ingredients: Vec<Ingredient>,
}