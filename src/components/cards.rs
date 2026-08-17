use dioxus::prelude::*;
use crate::components::RecipeCard;

#[component]
pub fn Cards() -> Element {
    rsx! {
        div { class: "px-[20%]",

            div { class: "grid grid-cols-3 gap-4",

                for _ in 0..9 {
                    RecipeCard {}
                }
            }
        }
    }
}
