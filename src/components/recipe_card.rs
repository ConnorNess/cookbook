use dioxus::prelude::*;

#[component]
pub fn RecipeCard() -> Element {
    rsx! {
        div { class: "rounded-lg border bg-white p-4 shadow-sm hover:shadow-md transition-shadow",

            h3 { class: "text-base font-semibold text-gray-900", "Recipe title" }
            p { class: "mt-1 text-sm text-gray-600", "Subdescription of the recipe" }
        }
    }
}