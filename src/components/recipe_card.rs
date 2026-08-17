use dioxus::prelude::*;

#[component]
pub fn RecipeCard() -> Element {
    rsx! {
        div {
            p { "Title of recipe" }
        }
    }
}
