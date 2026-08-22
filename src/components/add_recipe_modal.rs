use crate::models::{Ingredient, IngredientStep, Recipe, Step, Subsection};
use dioxus::prelude::*;

fn saved_ingredients(ingredients: &[IngredientStep]) -> Vec<IngredientStep> {
    ingredients
        .iter()
        .filter_map(|ingredient| match ingredient {
            IngredientStep::Single(ingredient) if !ingredient.name.trim().is_empty() => {
                Some(IngredientStep::Single(ingredient.clone()))
            }
            IngredientStep::Group(group) if !group.name.trim().is_empty() => {
                let valid_ingredients = group
                    .subsection
                    .iter()
                    .filter(|ingredient| !ingredient.name.trim().is_empty())
                    .cloned()
                    .collect::<Vec<_>>();

                (!valid_ingredients.is_empty()).then(|| {
                    IngredientStep::Group(Subsection {
                        name: group.name.clone(),
                        subsection: valid_ingredients,
                    })
                })
            }
            _ => None,
        })
        .collect()
}

#[component]
pub fn AddRecipeModal(
    recipe: Option<Recipe>,
    on_close: EventHandler<()>,
    on_save: EventHandler<Recipe>,
) -> Element {
    let initial_name = recipe
        .as_ref()
        .map(|recipe| recipe.name.clone())
        .unwrap_or_default();
    let initial_icon = recipe
        .as_ref()
        .map(|recipe| recipe.icon.clone())
        .unwrap_or_default();
    let initial_notes = recipe
        .as_ref()
        .and_then(|recipe| recipe.notes.clone())
        .unwrap_or_default();
    let initial_steps = recipe
        .as_ref()
        .map(|recipe| {
            recipe
                .steps
                .iter()
                .flatten()
                .map(|step| step.step.clone())
                .collect()
        })
        .unwrap_or_else(|| vec![String::new()]);
    let initial_ingredients = recipe
        .as_ref()
        .map(|recipe| recipe.ingredients.clone())
        .unwrap_or_default();
    let mut name = use_signal(move || initial_name);
    let mut icon = use_signal(move || initial_icon);
    let mut notes = use_signal(move || initial_notes);
    let mut steps = use_signal(move || initial_steps);
    let mut ingredients = use_signal(move || initial_ingredients);

    rsx! {
        div {
            class: "fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4",
            role: "presentation",
            onclick: move |_| on_close.call(()),
            form {
                class: "max-h-[90vh] w-full max-w-3xl overflow-y-auto rounded-2xl bg-white p-6 text-gray-900 shadow-2xl",
                role: "dialog",
                aria_modal: "true",
                aria_labelledby: "add-recipe-modal-title",
                onclick: move |event| event.stop_propagation(),
                onsubmit: move |event| {
                    event.prevent_default();
                    on_save
                        .call(Recipe {
                            name: name(),
                            icon: icon(),
                            notes: (!notes().trim().is_empty()).then(|| notes()),
                            ingredients: saved_ingredients(&ingredients()),
                            steps: vec![
                                steps()
                                    .into_iter()
                                    .filter(|step| !step.trim().is_empty())
                                    .map(|step| Step { step, notes: None })
                                    .collect(),
                            ],
                        });
                },
                div { class: "flex items-center justify-between gap-4",
                    h2 {
                        id: "add-recipe-modal-title",
                        class: "text-2xl font-bold",
                        "Add recipe"
                    }
                    button {
                        class: "rounded-lg px-2 py-1 text-2xl leading-none text-gray-500 hover:bg-gray-100 hover:text-gray-900",
                        r#type: "button",
                        aria_label: "Close add recipe form",
                        onclick: move |_| on_close.call(()),
                        "×"
                    }
                }
                div { class: "mt-6 grid grid-cols-[1fr_auto] gap-4",
                    label { class: "grid gap-1 text-sm font-medium",
                        "Name"
                        input {
                            class: "rounded-lg border border-gray-300 px-3 py-2 text-base outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-100",
                            value: "{name}",
                            required: true,
                            autofocus: true,
                            oninput: move |event| name.set(event.value()),
                        }
                    }
                    label { class: "grid gap-1 text-sm font-medium",
                        "Icon"
                        input {
                            class: "w-20 rounded-lg border border-gray-300 px-3 py-2 text-center text-xl outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-100",
                            value: "{icon}",
                            maxlength: "4",
                            aria_label: "Recipe icon",
                            oninput: move |event| icon.set(event.value()),
                        }
                    }
                }
                label { class: "mt-4 grid gap-1 text-sm font-medium",
                    "Notes"
                    textarea {
                        class: "min-h-24 rounded-lg border border-gray-300 px-3 py-2 text-base outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-100",
                        value: "{notes}",
                        oninput: move |event| notes.set(event.value()),
                    }
                }
                div { class: "mt-6 grid gap-6 border-t border-gray-300 pt-5 md:grid-cols-2",
                    div { class: "min-h-64 border-r-0 border-gray-300 pr-0 md:border-r md:pr-6",
                        h3 { class: "text-lg font-semibold", "Ingredients" }
                        div { class: "mt-3 space-y-3",
                            for (index , ingredient) in ingredients().into_iter().enumerate() {
                                match ingredient {
                                    IngredientStep::Single(Ingredient { name, amount }) => rsx! {
                                        div { class: "flex items-center gap-2",
                                            input {
                                                class: "min-w-0 flex-1 rounded-lg border border-gray-300 px-3 py-2 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-100",
                                                value: "{name}",
                                                placeholder: "Ingredient",
                                                aria_label: "Ingredient name",
                                                oninput: move |event| ingredients.with_mut(|ingredients| {
                                                    if let IngredientStep::Single(ingredient) = &mut ingredients[index] {
                                                        ingredient.name = event.value();
                                                    }
                                                }),
                                            }
                                            input {
                                                class: "w-24 shrink-0 rounded-lg border border-gray-300 px-3 py-2 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-100",
                                                value: "{amount}",
                                                placeholder: "Amount",
                                                aria_label: "Ingredient amount",
                                                oninput: move |event| ingredients.with_mut(|ingredients| {
                                                    if let IngredientStep::Single(ingredient) = &mut ingredients[index] {
                                                        ingredient.amount = event.value();
                                                    }
                                                }),
                                            }
                                            button {
                                                class: "rounded p-2 text-gray-400 hover:bg-gray-100 hover:text-red-600",
                                                r#type: "button",
                                                aria_label: "Remove ingredient",
                                                onclick: move |_| ingredients.with_mut(|ingredients| { ingredients.remove(index); }),
                                                "x"
                                            }
                                        }
                                    },
                                    IngredientStep::Group(Subsection { name, subsection }) => rsx! {
                                        div { class: "rounded-lg border border-gray-200 p-3",
                                            div { class: "flex items-center gap-2",
                                                input {
                                                    class: "min-w-0 flex-1 rounded-lg border border-gray-300 px-3 py-2 font-medium outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-100",
                                                    value: "{name}",
                                                    placeholder: "Subsection name",
                                                    aria_label: "Subsection name",
                                                    oninput: move |event| ingredients.with_mut(|ingredients| {
                                                        if let IngredientStep::Group(subsection) = &mut ingredients[index] {
                                                            subsection.name = event.value();
                                                        }
                                                    }),
                                                }
                                                button {
                                                    class: "rounded p-2 text-gray-400 hover:bg-gray-100 hover:text-red-600",
                                                    r#type: "button",
                                                    aria_label: "Remove subsection",
                                                    onclick: move |_| ingredients.with_mut(|ingredients| { ingredients.remove(index); }),
                                                    "x"
                                                }
                                            }
                                            div { class: "mt-3 space-y-2 pl-4",
                                                for (subsection_index , ingredient) in subsection.into_iter().enumerate() {
                                                    div { class: "flex items-center gap-2",
                                                        input {
                                                            class: "min-w-0 flex-1 rounded-lg border border-gray-300 px-3 py-2 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-100",
                                                            value: "{ingredient.name}",
                                                            placeholder: "Ingredient",
                                                            aria_label: "Subsection ingredient name",
                                                            oninput: move |event| ingredients.with_mut(|ingredients| {
                                                                if let IngredientStep::Group(subsection) = &mut ingredients[index] {
                                                                    subsection.subsection[subsection_index].name = event.value();
                                                                }
                                                            }),
                                                        }
                                                        input {
                                                            class: "w-24 shrink-0 rounded-lg border border-gray-300 px-3 py-2 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-100",
                                                            value: "{ingredient.amount}",
                                                            placeholder: "Amount",
                                                            aria_label: "Subsection ingredient amount",
                                                            oninput: move |event| ingredients.with_mut(|ingredients| {
                                                                if let IngredientStep::Group(subsection) = &mut ingredients[index] {
                                                                    subsection.subsection[subsection_index].amount = event.value();
                                                                }
                                                            }),
                                                        }
                                                        button {
                                                            class: "rounded p-2 text-gray-400 hover:bg-gray-100 hover:text-red-600",
                                                            r#type: "button",
                                                            aria_label: "Remove subsection ingredient",
                                                            onclick: move |_| ingredients.with_mut(|ingredients| {
                                                                if let IngredientStep::Group(subsection) = &mut ingredients[index] {
                                                                    subsection.subsection.remove(subsection_index);
                                                                }
                                                            }),
                                                            "x"
                                                        }
                                                    }
                                                }
                                                button {
                                                    class: "flex h-8 items-center gap-1 rounded border border-gray-300 px-2 text-sm font-medium text-gray-700 hover:border-indigo-600 hover:text-indigo-600",
                                                    r#type: "button",
                                                    aria_label: "Add ingredient to subsection",
                                                    onclick: move |_| ingredients.with_mut(|ingredients| {
                                                        if let IngredientStep::Group(subsection) = &mut ingredients[index] {
                                                            subsection.subsection.push(Ingredient { name: String::new(), amount: String::new() });
                                                        }
                                                    }),
                                                    "+ Add ingredient"
                                                }
                                            }
                                        }
                                    },
                                }
                            }
                        }
                        div { class: "mt-4 flex flex-wrap gap-3 border-t border-gray-300 pt-4",
                            button {
                                class: "flex items-center gap-2 rounded-lg border border-gray-400 px-3 py-2 text-sm font-medium hover:border-indigo-600 hover:text-indigo-600",
                                r#type: "button",
                                onclick: move |_| ingredients.with_mut(|ingredients| ingredients.push(IngredientStep::Single(Ingredient { name: String::new(), amount: String::new() }))),
                                "+ Add ingredient"
                            }
                            button {
                                class: "flex items-center gap-2 rounded-lg border border-gray-400 px-3 py-2 text-sm font-medium hover:border-indigo-600 hover:text-indigo-600",
                                r#type: "button",
                                onclick: move |_| ingredients.with_mut(|ingredients| ingredients.push(IngredientStep::Group(Subsection { name: String::new(), subsection: vec![Ingredient { name: String::new(), amount: String::new() }] }))),
                                "+ Add subsection"
                            }
                        }
                    }
                    div {
                        h3 { class: "text-lg font-semibold", "Steps" }
                        div { class: "mt-3 space-y-3",
                            for (index , step) in steps().into_iter().enumerate() {
                                div { class: "flex items-center gap-2",
                                    input {
                                        class: "min-w-0 flex-1 rounded-lg border border-gray-300 px-3 py-2 outline-none focus:border-indigo-500 focus:ring-2 focus:ring-indigo-100",
                                        value: "{step}",
                                        oninput: move |event| steps.with_mut(|steps| steps[index] = event.value()),
                                    }
                                    button {
                                        class: "rounded p-2 text-gray-400 hover:bg-gray-100 hover:text-red-600",
                                        r#type: "button",
                                        aria_label: "Remove step",
                                        disabled: steps().len() == 1,
                                        onclick: move |_| {
                                            steps
                                                .with_mut(|steps| {
                                                    if steps.len() > 1 {
                                                        steps.remove(index);
                                                    }
                                                })
                                        },
                                        "×"
                                    }
                                }
                            }
                        }
                        button {
                            class: "mt-4 flex h-10 w-10 items-center justify-center rounded-full border border-gray-400 text-xl font-semibold hover:border-indigo-600 hover:text-indigo-600",
                            r#type: "button",
                            aria_label: "Add step",
                            onclick: move |_| steps.with_mut(|steps| steps.push(String::new())),
                            "+"
                        }
                    }
                }
                div { class: "mt-6 flex justify-end gap-3",
                    button {
                        class: "rounded-lg px-4 py-2 font-medium text-gray-700 hover:bg-gray-100",
                        r#type: "button",
                        onclick: move |_| on_close.call(()),
                        "Cancel"
                    }
                    button {
                        class: "rounded-lg bg-indigo-600 px-4 py-2 font-medium text-white hover:bg-indigo-700",
                        r#type: "submit",
                        "Save recipe"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::saved_ingredients;
    use crate::models::{Ingredient, IngredientStep, Subsection};

    #[test]
    fn saves_only_complete_ingredient_entries() {
        let ingredients = vec![
            IngredientStep::Single(Ingredient {
                name: "Carrot".to_string(),
                amount: "2".to_string(),
            }),
            IngredientStep::Single(Ingredient {
                name: "  ".to_string(),
                amount: "1 cup".to_string(),
            }),
            IngredientStep::Group(Subsection {
                name: "Breading".to_string(),
                subsection: vec![
                    Ingredient {
                        name: "Flour".to_string(),
                        amount: "100 g".to_string(),
                    },
                    Ingredient {
                        name: String::new(),
                        amount: "1 tsp".to_string(),
                    },
                ],
            }),
            IngredientStep::Group(Subsection {
                name: String::new(),
                subsection: vec![Ingredient {
                    name: "Ignored".to_string(),
                    amount: String::new(),
                }],
            }),
            IngredientStep::Group(Subsection {
                name: "Empty".to_string(),
                subsection: vec![Ingredient {
                    name: " ".to_string(),
                    amount: String::new(),
                }],
            }),
        ];

        assert_eq!(
            saved_ingredients(&ingredients),
            vec![
                IngredientStep::Single(Ingredient {
                    name: "Carrot".to_string(),
                    amount: "2".to_string(),
                }),
                IngredientStep::Group(Subsection {
                    name: "Breading".to_string(),
                    subsection: vec![Ingredient {
                        name: "Flour".to_string(),
                        amount: "100 g".to_string(),
                    }],
                }),
            ]
        );
    }
}
