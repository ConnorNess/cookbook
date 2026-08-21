use crate::components::RecipeCard;
use crate::models::Recipe;
use dioxus::prelude::*;

#[component]
pub fn Cards() -> Element {
    // replace with json loads
    let recipes = vec![
        Recipe {
            name: "Test".to_string(),
            notes: Some("Notes".to_string()),
            ingredients: vec![],
            steps: vec![vec![]],
        };
        9
    ];

    rsx! {
        div { class: "px-[20%]",
            div { class: "grid grid-cols-3 gap-4",
                for recipe in recipes {
                    RecipeCard { recipe }
                }
            }
        }
    }
}
