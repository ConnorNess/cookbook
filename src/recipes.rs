use crate::models::Recipe;

const FRIED_CHICKEN: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/data/fried_chicken.json"
));
const MISO_PASTA: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data/miso_pasta.json"));

/// Loads every recipe embedded into the application binary.
pub fn load_recipes() -> Result<Vec<Recipe>, serde_json::Error> {
    [FRIED_CHICKEN, MISO_PASTA]
        .into_iter()
        .map(serde_json::from_str)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::load_recipes;
    use crate::models::IngredientStep;

    #[test]
    fn loads_all_embedded_recipes() {
        let recipes = load_recipes().expect("embedded recipe JSON should be valid");

        assert_eq!(recipes.len(), 2);
        assert_eq!(recipes[0].name, "Fried chicken 🍗");
        assert_eq!(recipes[1].name, "Miso Pasta 🍝");

        let IngredientStep::Group(marinade) = &recipes[0].ingredients[1] else {
            panic!("fried chicken marinade should be a grouped ingredient");
        };
        assert_eq!(marinade.name, "Marinade");
        assert_eq!(marinade.subsection[0].name, "Soy");
    }
}
