use dioxus::prelude::*;

use crate::components::controls::{CheckboxOption, RadioOption};
use crate::domain::options::{AdditionalOptions, OrganizationCriteria};

/// Seção 2: Critério de organização e opções adicionais.
#[component]
pub fn FiltersSection(
    mut criteria: Signal<OrganizationCriteria>,
    mut options: Signal<AdditionalOptions>,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            span { class: "text-lg", "2. Filtros e Critérios" }
            div { class: "grid grid-cols-[1.45fr_1fr] gap-6 ml-2",
                div { class: "flex flex-col gap-2",
                    span { class: "text-sm font-medium text-white", "Critério de Organização" }
                    div { class: "flex flex-col gap-2",
                        RadioOption {
                            name: "organization-criteria",
                            label: "Por Tipo de Arquivo (Imagens, Documentos, Vídeos, Compactados)",
                            selected: criteria() == OrganizationCriteria::FileType,
                            on_select: move |_| criteria.set(OrganizationCriteria::FileType),
                        }
                        RadioOption {
                            name: "organization-criteria",
                            label: "Por Data de Modificação (Ano / Mês / Dia)",
                            selected: criteria() == OrganizationCriteria::ModifiedDate,
                            on_select: move |_| criteria.set(OrganizationCriteria::ModifiedDate),
                        }
                        RadioOption {
                            name: "organization-criteria",
                            label: "Por Extensão (.pdf, .zip, .rs, .png)",
                            selected: criteria() == OrganizationCriteria::Extension,
                            on_select: move |_| criteria.set(OrganizationCriteria::Extension),
                        }
                        RadioOption {
                            name: "organization-criteria",
                            label: "Customizado",
                            selected: criteria() == OrganizationCriteria::Custom,
                            on_select: move |_| criteria.set(OrganizationCriteria::Custom),
                        }
                    }
                }
                div { class: "flex flex-col gap-2",
                    span { class: "text-sm font-medium text-white", "Opções Adicionais" }
                    div { class: "flex flex-col gap-2",
                        CheckboxOption {
                            label: "Agrupar por categoria principal",
                            checked: options().group_by_category,
                            on_toggle: move |val| options.write().group_by_category = val,
                        }
                        CheckboxOption {
                            label: "Criar subpastas automaticamente",
                            checked: options().create_subfolders,
                            on_toggle: move |val| options.write().create_subfolders = val,
                        }
                        CheckboxOption {
                            label: "Ignorar arquivos menores que 10 KB",
                            checked: options().ignore_under_10kb,
                            on_toggle: move |val| options.write().ignore_under_10kb = val,
                        }
                        CheckboxOption {
                            label: "Mover em vez de copiar",
                            checked: options().move_instead_of_copy,
                            on_toggle: move |val| options.write().move_instead_of_copy = val,
                        }
                    }
                }
            }
        }
    }
}
