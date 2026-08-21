use crate::models::Recipe;
use dioxus::prelude::*;

#[component]
pub fn RecipeCard(recipe: Recipe) -> Element {
    rsx! {
        div { class: "rounded-lg border bg-white p-4 shadow-sm hover:shadow-md transition-shadow cursor-pointer",

            h3 { class: "text-base font-semibold text-gray-900", "{recipe.name}" }

            p { class: "mt-1 text-sm text-gray-600", "{recipe.notes.as_deref().unwrap_or(\"\")}" }
        }
    }
}
