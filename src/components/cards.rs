use dioxus::prelude::*;
use crate::components::RecipeCard;

#[component]
pub fn Cards() -> Element {
    rsx! {
        div {
            for _ in 0..5 {
                RecipeCard {}
            }
        }
    }
}