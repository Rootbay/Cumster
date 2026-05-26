use dioxus::prelude::*;
use shared::models::registry::{RegistryValue, RegistryValueData};
use super::helpers::format_value_data;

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
                        style: "position: sticky; top: 0; background: rgba(15,23,42,0.8); backdrop-filter: blur(10px); z-index: 10;",
                        tr {
                            th { style: "padding: 10px 16px; color: #94a3b8; font-weight: 600; font-size: 11px; text-transform: uppercase; border-bottom: 1px solid rgba(255,255,255,0.06);", "Name" }
                            th { style: "padding: 10px 16px; color: #94a3b8; font-weight: 600; font-size: 11px; text-transform: uppercase; border-bottom: 1px solid rgba(255,255,255,0.06);", "Type" }
                            th { style: "padding: 10px 16px; color: #94a3b8; font-weight: 600; font-size: 11px; text-transform: uppercase; border-bottom: 1px solid rgba(255,255,255,0.06);", "Data" }
                            th { style: "padding: 10px 16px; color: #94a3b8; font-weight: 600; font-size: 11px; text-transform: uppercase; border-bottom: 1px solid rgba(255,255,255,0.06); text-align: right;", "Actions" }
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
                                        style: "border-bottom: 1px solid rgba(255,255,255,0.02); hover:background: rgba(255,255,255,0.03); transition: background 0.1s;",
                                        td {
                                            style: "padding: 8px 16px; font-weight: 500; color: #cbd5e1; display: flex; align-items: center; gap: 8px;",
                                            span { style: "font-size: 14px; color: #d97706;", "📄" }
                                            "{display_name}"
                                        }
                                        td { style: "padding: 8px 16px; font-family: monospace; font-size: 12px; color: #94a3b8;", "{v_type}" }
                                        td {
                                            style: "padding: 8px 16px; color: #cbd5e1; font-family: monospace; font-size: 12px; max-width: 400px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                                            title: "{data_str}",
                                            "{data_str}"
                                        }
                                        td {
                                            style: "padding: 8px 16px; text-align: right; display: flex; gap: 6px; justify-content: flex-end;",
                                            button {
                                                style: "background: rgba(217, 119, 6, 0.12); border: 1px solid rgba(217, 119, 6, 0.22); border-radius: 4px; color: #d97706; padding: 4px 8px; font-size: 11px; cursor: pointer; hover:background: rgba(217, 119, 6, 0.22); transition: all 0.2s;",
                                                onclick: move |_| {
                                                    on_edit.call(val_clone.clone());
                                                },
                                                "Edit"
                                            }
                                            button {
                                                style: "background: rgba(239, 68, 68, 0.1); border: 1px solid rgba(239, 68, 68, 0.2); border-radius: 4px; color: #ef4444; padding: 4px 8px; font-size: 11px; cursor: pointer; hover:background: rgba(239, 68, 68, 0.2); transition: all 0.2s;",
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
