use dioxus::prelude::*;

/// Botão de rádio customizado mantendo `<input type="radio">` acessível.
#[component]
pub fn RadioOption(
    name: &'static str,
    label: &'static str,
    selected: bool,
    on_select: EventHandler<()>,
) -> Element {
    rsx! {
        label { class: "flex items-center gap-2.5 cursor-pointer select-none text-sm text-slate-200 hover:text-white",
            input {
                r#type: "radio",
                name,
                class: "sr-only",
                checked: selected,
                onchange: move |_| on_select.call(()),
            }
            span {
                class: if selected {
                    "w-4 h-4 rounded-full bg-orange-600 border border-orange-600 flex items-center justify-center shrink-0"
                } else {
                    "w-4 h-4 rounded-full border border-slate-500 bg-transparent flex items-center justify-center shrink-0"
                },
                if selected {
                    span { class: "w-1.5 h-1.5 rounded-full bg-white" }
                }
            }
            span { "{label}" }
        }
    }
}

/// Checkbox customizada mantendo `<input type="checkbox">` acessível.
#[component]
pub fn CheckboxOption(
    label: &'static str,
    checked: bool,
    on_toggle: EventHandler<bool>,
) -> Element {
    rsx! {
        label { class: "flex items-center gap-2.5 cursor-pointer select-none text-sm text-slate-200 hover:text-white",
            input {
                r#type: "checkbox",
                class: "sr-only",
                checked,
                onchange: move |evt| on_toggle.call(evt.checked()),
            }
            span {
                class: if checked {
                    "w-4 h-4 rounded bg-orange-600 border border-orange-600 flex items-center justify-center shrink-0"
                } else {
                    "w-4 h-4 rounded border border-slate-500 bg-transparent flex items-center justify-center shrink-0"
                },
                if checked {
                    svg {
                        class: "w-3 h-3 text-white",
                        view_box: "0 0 12 12",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        path { d: "M2.5 6.5 L5 9 L9.5 3.5" }
                    }
                }
            }
            span { "{label}" }
        }
    }
}
