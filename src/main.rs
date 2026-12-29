use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::html::col::span;
use dioxus::prelude::*;
use lucide_dioxus::{Folder, FolderOpen};

const TAILWIND_CSS: &str = include_str!("../assets/tailwind.css");
fn main() {
    let mut teste: i32 = 0;
    let config = Config::new().with_menu(None).with_window(
        WindowBuilder::new()
            .with_title("Organizador de arquivos")
            .with_inner_size(LogicalSize::new(800.0, 450.0))
            .with_min_inner_size(LogicalSize::new(800.0, 450.0))
            .with_max_inner_size(LogicalSize::new(800.0, 450.0)),
    );
    dioxus::LaunchBuilder::desktop()
        .with_cfg(config)
        .launch(App);
}

#[component]
fn App() -> Element {
    let mut pasta = use_signal(String::new);

    rsx! {
        style { "{TAILWIND_CSS}" }
        main { class: "min-h-screen bg-default-background p-6 flex flex-col text-white",
            div { class: "flex flex-col gap-1",
                span { class: "text-lg", "1. Selecionar Pasta" }
                div { class: "flex gap-2 ml-2 flex-col",
                    span { class: "text-sm", "Pasta para organizar:" }
                    div { class: "flex gap-2 relative items-center",
                        input {
                            r#type: "text",
                            class: "flex-1 bg-default-input border border-slate-700 rounded-md px-3 py-2 text-sm text-slate-100 outline-none focus:border-slate-500",
                            placeholder: "C:\\Users\\...\\Downloads",
                            value: "{pasta}",
                            oninput: move |evt| pasta.set(evt.value()),
                        }
                        button {
                            class: "absolute text-slate-200 right-6 cursor-pointer",
                            onclick: move |_| async move {
                                if let Some(folder) = rfd::AsyncFileDialog::new().pick_folder().await {
                                    pasta.set(folder.path().display().to_string());
                                }
                            },
                            Folder { size: 16, class: "text-slate-200 " }
                        }
                    }
                }
            }
        }
    }
}
