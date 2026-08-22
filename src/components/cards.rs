use crate::components::RecipeCard;
use crate::recipes::load_recipes;
use dioxus::prelude::*;

#[component]
pub fn Cards() -> Element {
    match load_recipes() {
        Ok(recipes) => rsx! {
            div { class: "px-[20%]",
                div { class: "grid grid-cols-3 gap-4",
                    for recipe in recipes {
                        RecipeCard { recipe }
                    }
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
