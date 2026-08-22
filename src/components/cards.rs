use crate::components::{AddRecipeModal, RecipeCard, RecipeModal};
use crate::models::Recipe;
use crate::recipes::load_recipes;
use dioxus::prelude::*;

#[component]
pub fn Cards() -> Element {
    let mut recipes = use_signal(|| load_recipes().unwrap_or_default());
    let mut selected_recipe = use_signal(|| None::<Recipe>);
    let mut show_add_recipe = use_signal(|| false);

    rsx! {
        div { class: "mx-auto max-w-6xl px-6 py-6",
            nav { class: "mb-8 flex items-center justify-between border-b border-white/15 pb-5",
                h1 { class: "text-2xl font-bold", "Cookbook" }
                button { class: "rounded-lg bg-indigo-600 px-4 py-2 font-semibold text-white shadow-sm hover:bg-indigo-700", r#type: "button", onclick: move |_| show_add_recipe.set(true), "+ Add recipe" }
            }
            div { class: "grid gap-4 sm:grid-cols-2 lg:grid-cols-3",
                for recipe in recipes() {
                    RecipeCard { recipe: recipe.clone(), on_open: move |_| selected_recipe.set(Some(recipe.clone())) }
                }
            }
        }
        if let Some(recipe) = selected_recipe() {
            RecipeModal { recipe, on_close: move |_| selected_recipe.set(None) }
        }
        if show_add_recipe() {
            AddRecipeModal {
                recipe: None,
                on_close: move |_| show_add_recipe.set(false),
                on_save: move |recipe| { recipes.with_mut(|recipes| recipes.push(recipe)); show_add_recipe.set(false); },
            }
        }
    }
}
