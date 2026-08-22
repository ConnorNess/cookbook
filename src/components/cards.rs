use crate::components::{RecipeCard, RecipeModal};
use crate::models::Recipe;
use crate::recipes::load_recipes;
use dioxus::prelude::*;

#[component]
pub fn Cards() -> Element {
    let mut selected_recipe = use_signal(|| None::<Recipe>);

    match load_recipes() {
        Ok(recipes) => rsx! {
            div { class: "px-[20%]",
                div { class: "grid grid-cols-3 gap-4",
                    for recipe in recipes {
                        RecipeCard {
                            recipe: recipe.clone(),
                            on_open: move |_| selected_recipe.set(Some(recipe.clone())),
                        }
                    }
                }
            }
            if let Some(recipe) = selected_recipe() {
                RecipeModal {
                    recipe,
                    on_close: move |_| selected_recipe.set(None),
                }
            }
        },
        Err(error) => rsx! {
            div { class: "px-[20%] py-8 text-red-700", role: "alert",
                "Unable to load recipes: {error}"
            }
        },
    }
}
