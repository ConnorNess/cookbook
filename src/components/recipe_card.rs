use crate::models::Recipe;
use dioxus::prelude::*;

#[component]
pub fn RecipeCard(recipe: Recipe, on_open: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "flex w-full items-center justify-between gap-4 rounded-lg border bg-white p-4 text-left shadow-sm transition-shadow hover:shadow-md cursor-pointer",
            r#type: "button",
            onclick: move |_| on_open.call(()),

            div {
                h3 { class: "text-base font-semibold text-gray-900", "{recipe.name}" }

                if let Some(notes) = recipe.notes.as_deref() {
                    if !notes.trim().is_empty() {
                        p { class: "mt-1 text-sm text-gray-600", "{notes}" }
                    }
                }
            }

            span { class: "shrink-0 text-5xl leading-none", aria_hidden: "true", "{recipe.icon}" }
        }
    }
}
