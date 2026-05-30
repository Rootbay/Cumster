use dioxus::prelude::*;
use shared::models::registry::{RegistryValue, RegistryValueData};
use super::helpers::format_value_data;
use lucide_dioxus::File;

#[allow(non_snake_case)]
#[component]
pub fn RegistryValueList(
    values: Signal<Vec<RegistryValue>>,
    on_edit: EventHandler<RegistryValue>,
    on_delete: EventHandler<String>,
) -> Element {
    rsx! {
        // Right Column: Contents
        div {
            style: "flex: 1; display: flex; flex-direction: column; overflow: hidden;",
            
            // Table container
            div {
                style: "flex: 1; overflow-y: auto; background: rgba(0,0,0,0.15);",
                table {
                    style: "width: 100%; border-collapse: collapse; text-align: left;",
                    thead {
                        style: "position: sticky; top: 0; background: var(--surface-solid); backdrop-filter: blur(8px); z-index: 10;",
                        tr {
                            th { style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle);", "Name" }
                            th { style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle);", "Type" }
                            th { style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle);", "Data" }
                            th { style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle); text-align: right;", "Actions" }
                        }
                    }
                    tbody {
                        for val in values() {
                            {
                                let name = val.name.clone();
                                let display_name = if name.is_empty() { "(Default)".to_string() } else { name.clone() };
                                let v_type = match &val.data {
                                    RegistryValueData::String(_) => "REG_SZ",
                                    RegistryValueData::ExpandString(_) => "REG_EXPAND_SZ",
                                    RegistryValueData::MultiString(_) => "REG_MULTI_SZ",
                                    RegistryValueData::Dword(_) => "REG_DWORD",
                                    RegistryValueData::Qword(_) => "REG_QWORD",
                                    RegistryValueData::Binary(_) => "REG_BINARY",
                                    RegistryValueData::None => "REG_NONE",
                                };
                                let data_str = format_value_data(&val.data);
                                let val_clone = val.clone();
 
                                rsx! {
                                    tr {
                                        key: "{name}",
                                        class: "client-row",
                                        style: "border-bottom: 1px solid var(--border-subtle);",
                                        td {
                                            style: "padding: 8px 16px; font-weight: 500; color: var(--text-primary); display: flex; align-items: center; gap: 8px; font-size: 13px;",
                                            File { size: 13, class: "opacity-80 flex-shrink-0 text-[var(--accent)]" }
                                            "{display_name}"
                                        }
                                        td { style: "padding: 8px 16px; font-family: monospace; font-size: 12px; color: var(--text-secondary);", "{v_type}" }
                                        td {
                                            style: "padding: 8px 16px; color: var(--text-primary); font-family: monospace; font-size: 12px; max-width: 400px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                                            title: "{data_str}",
                                            "{data_str}"
                                        }
                                        td {
                                            style: "padding: 8px 16px; text-align: right; display: flex; gap: 6px; justify-content: flex-end;",
                                            button {
                                                style: "background: rgba(255, 123, 36, 0.12); border: 1px solid rgba(255, 123, 36, 0.22); border-radius: 4px; color: var(--accent); padding: 4px 8px; font-size: 11px; font-weight: 600; cursor: pointer; transition: all 0.2s; hover:background: rgba(255, 123, 36, 0.22);",
                                                onclick: move |_| {
                                                    on_edit.call(val_clone.clone());
                                                },
                                                "Edit"
                                            }
                                            button {
                                                style: "background: rgba(255, 51, 51, 0.12); border: 1px solid rgba(255, 51, 51, 0.22); border-radius: 4px; color: var(--severity-high); padding: 4px 8px; font-size: 11px; font-weight: 600; cursor: pointer; transition: all 0.2s; hover:background: rgba(255, 51, 51, 0.22);",
                                                onclick: move |_| {
                                                    on_delete.call(name.clone());
                                                },
                                                "Delete"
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
}
