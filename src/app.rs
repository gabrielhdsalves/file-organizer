use dioxus::prelude::*;

use crate::components::filters_section::FiltersSection;
use crate::components::folder_selector::FolderSelector;
use crate::domain::options::{AdditionalOptions, OrganizationCriteria};

const TAILWIND_CSS: &str = include_str!("../assets/tailwind.css");

/// Componente raiz da aplicação.
#[component]
pub fn App() -> Element {
    let folder_path = use_signal(String::new);
    let criteria = use_signal(OrganizationCriteria::default);
    let options = use_signal(AdditionalOptions::default);

    rsx! {
        style { "{TAILWIND_CSS}" }
        main { class: "min-h-screen bg-default-background p-6 gap-4 flex flex-col text-white",
            FolderSelector { folder_path }
            div { class: "flex h-0.5 w-full bg-white/35 rounded-full" }
            FiltersSection { criteria, options }
        }
    }
}
