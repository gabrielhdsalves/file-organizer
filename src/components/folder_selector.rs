use dioxus::prelude::*;
use lucide_dioxus::{Folder, Search};

/// Seção 1: Seleção da pasta de origem e resumo dos arquivos encontrados.
#[component]
pub fn FolderSelector(mut folder_path: Signal<String>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            span { class: "text-lg", "1. Selecionar Pasta" }
            div { class: "flex gap-2 ml-2 flex-col",
                span { class: "text-sm", "Pasta para organizar:" }
                div { class: "flex gap-2 relative items-center",
                    input {
                        r#type: "text",
                        class: "flex-1 bg-default-input border border-slate-700 rounded-md pl-3 pr-10 py-2 text-sm text-slate-100 outline-none focus:border-slate-500",
                        placeholder: "C:\\Users\\...\\Downloads",
                        value: "{folder_path}",
                        oninput: move |evt| folder_path.set(evt.value()),
                    }
                    button {
                        r#type: "button",
                        title: "Selecionar pasta",
                        class: "absolute right-3 text-slate-200 hover:text-white cursor-pointer",
                        onclick: move |_| async move {
                            if let Some(folder) = rfd::AsyncFileDialog::new().pick_folder().await {
                                folder_path.set(folder.path().display().to_string());
                            }
                        },
                        Folder { size: 16 }
                    }
                }
                div { class: "bg-default-info p-4 rounded-lg h-4 flex items-center justify-start w-fit",
                    Search { size: 16, class: "text-white/70 shrink-0 mr-2" }
                    span { class: "text-white/70 text-sm", "148 arquivos encontrados (8.4 GB)" }
                }
            }
        }
    }
}
