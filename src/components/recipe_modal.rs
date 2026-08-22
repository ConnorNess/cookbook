use crate::models::{Ingredient, IngredientStep, Recipe};
use dioxus::prelude::*;

/// Displays the complete details for a selected recipe.
#[component]
pub fn RecipeModal(recipe: Recipe, on_close: EventHandler<()>) -> Element {
    let steps = recipe.steps.iter().flatten().cloned().collect::<Vec<_>>();

    rsx! {
        div {
            class: "fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4",
            role: "presentation",
            onclick: move |_| on_close.call(()),

            section {
                class: "max-h-[90vh] w-full max-w-2xl overflow-y-auto rounded-xl bg-white p-6 text-gray-900 shadow-xl",
                role: "dialog",
                aria_modal: "true",
                aria_labelledby: "recipe-modal-title",
                onclick: move |event| event.stop_propagation(),

                div { class: "flex items-start justify-between gap-4",
                    div {
                        h2 { id: "recipe-modal-title", class: "text-2xl font-bold", "{recipe.name}" }
                        if let Some(notes) = recipe.notes.as_deref() {
                            if !notes.trim().is_empty() {
                                p { class: "mt-2 text-sm text-gray-600", "{notes}" }
                            }
                        }
                    }
                    button {
                        class: "rounded px-2 py-1 text-2xl leading-none text-gray-500 hover:bg-gray-100 hover:text-gray-900",
                        r#type: "button",
                        aria_label: "Close recipe",
                        onclick: move |_| on_close.call(()),
                        "×"
                    }
                }

                div { class: "mt-6 grid gap-6 md:grid-cols-2",
                    div {
                        h3 { class: "text-lg font-semibold", "Ingredients" }
                        ul { class: "mt-2 space-y-3",
                            for ingredient in recipe.ingredients.iter() {
                                IngredientListItem { ingredient: ingredient.clone() }
                            }
                        }
                    }

                    div {
                        h3 { class: "text-lg font-semibold", "Steps" }
                        ol { class: "mt-2 list-decimal space-y-3 pl-5",
                            for step in steps {
                                li {
                                    p { "{step.step}" }
                                    if let Some(notes) = step.notes.as_deref() {
                                        if !notes.trim().is_empty() {
                                            p { class: "mt-1 text-sm text-gray-600", "{notes}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn IngredientListItem(ingredient: IngredientStep) -> Element {
    match ingredient {
        IngredientStep::Single(Ingredient { name, amount }) => rsx! {
            li { class: "flex justify-between gap-4",
                span { "{name}" }
                if !amount.trim().is_empty() {
                    span { class: "text-gray-600", "{amount}" }
                }
            }
        },
        IngredientStep::Group(group) => rsx! {
            li {
                p { class: "font-medium", "{group.name}" }
                ul { class: "mt-1 space-y-1 pl-4",
                    for Ingredient { name, amount } in group.subsection {
                        li { class: "flex justify-between gap-4",
                            span { "{name}" }
                            if !amount.trim().is_empty() {
                                span { class: "text-gray-600", "{amount}" }
                            }
                        }
                    }
                }
            }
        },
    }
}
