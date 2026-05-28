use dioxus::prelude::*;
use shared::models::registry::{RegistryValue, RegistryValueData};

#[allow(non_snake_case)]
#[component]
pub fn NewKeyDialog(mut show: Signal<bool>, on_create: EventHandler<String>) -> Element {
    let mut new_key_name = use_signal(String::new);

    if !show() {
        return rsx! {};
    }

    rsx! {
        div { style: "position: absolute; inset: 0; background: rgba(0,0,0,0.6); backdrop-filter: blur(4px); display: flex; align-items: center; justify-content: center; z-index: 100;",
            div { style: "background: #1e293b; border: 1px solid rgba(255,255,255,0.1); border-radius: 12px; padding: 20px; width: 400px; display: flex; flex-direction: column; gap: 12px; box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.5);",
                div { style: "font-size: 15px; font-weight: 600; color: #fff;", "Create New Key" }
                div { style: "display: flex; flex-direction: column; gap: 4px;",
                    label { style: "font-size: 11px; color: #94a3b8; font-weight: 600;",
                        "KEY NAME"
                    }
                    input {
                        class: "premium-input premium-input-emerald",
                        style: "padding: 8px 12px; font-size: 13px; border-radius: 6px; box-sizing: border-box;",
                        value: "{new_key_name}",
                        oninput: move |e| new_key_name.set(e.value()),
                    }
                }
                div { style: "display: flex; justify-content: flex-end; gap: 8px; margin-top: 10px;",
                    button {
                        style: "padding: 6px 14px; background: transparent; border: 1px solid rgba(255,255,255,0.15); border-radius: 6px; color: #cbd5e1; cursor: pointer; hover:background: rgba(255,255,255,0.05);",
                        onclick: move |_| show.set(false),
                        "Cancel"
                    }
                    button {
                        style: "padding: 6px 14px; background: #22c55e; border: none; border-radius: 6px; color: #fff; font-weight: 500; cursor: pointer; hover:background: #16a34a;",
                        onclick: move |_| {
                            let name = new_key_name();
                            if !name.trim().is_empty() {
                                on_create.call(name);
                                show.set(false);
                            }
                        },
                        "Create"
                    }
                }
            }
        }
    }
}

#[allow(non_snake_case)]
#[component]
pub fn NewValueDialog(
    mut show: Signal<bool>,
    on_create: EventHandler<(String, RegistryValueData)>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut value_type = use_signal(|| "SZ".to_string());
    let mut data = use_signal(String::new);
    let mut error_msg = use_signal(String::new);

    if !show() {
        return rsx! {};
    }

    rsx! {
        div { style: "position: absolute; inset: 0; background: rgba(0,0,0,0.6); backdrop-filter: blur(4px); display: flex; align-items: center; justify-content: center; z-index: 100;",
            div { style: "background: #1e293b; border: 1px solid rgba(255,255,255,0.1); border-radius: 12px; padding: 20px; width: 440px; display: flex; flex-direction: column; gap: 12px; box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.5);",
                div { style: "font-size: 15px; font-weight: 600; color: #fff;", "Create New Value" }

                div { style: "display: flex; flex-direction: column; gap: 4px;",
                    label { style: "font-size: 11px; color: #94a3b8; font-weight: 600;",
                        "VALUE NAME"
                    }
                    input {
                        class: "premium-input",
                        style: "padding: 8px 12px; font-size: 13px; border-radius: 6px; box-sizing: border-box;",
                        value: "{name}",
                        oninput: move |e| name.set(e.value()),
                    }
                }

                div { style: "display: flex; flex-direction: column; gap: 4px;",
                    label { style: "font-size: 11px; color: #94a3b8; font-weight: 600;",
                        "VALUE TYPE"
                    }
                    select {
                        class: "premium-select",
                        value: "{value_type}",
                        onchange: move |e| {
                            value_type.set(e.value());
                            error_msg.set(String::new());
                        },
                        option { value: "SZ", "REG_SZ (String)" }
                        option { value: "EXPAND_SZ", "REG_EXPAND_SZ (Expandable String)" }
                        option { value: "MULTI_SZ", "REG_MULTI_SZ (Multi String)" }
                        option { value: "DWORD", "REG_DWORD (32-bit Integer)" }
                        option { value: "QWORD", "REG_QWORD (64-bit Integer)" }
                        option { value: "BINARY", "REG_BINARY (Binary Bytes)" }
                        option { value: "NONE", "REG_NONE (None)" }
                    }
                }

                div { style: "display: flex; flex-direction: column; gap: 4px;",
                    label { style: "font-size: 11px; color: #94a3b8; font-weight: 600;",
                        "VALUE DATA"
                    }
                    textarea {
                        class: "premium-input premium-input-mono",
                        style: "padding: 8px 12px; font-size: 13px; height: 80px; border-radius: 6px; resize: none; box-sizing: border-box;",
                        placeholder: "Enter data...",
                        value: "{data}",
                        oninput: move |e| {
                            data.set(e.value());
                            error_msg.set(String::new());
                        },
                    }
                }

                if !error_msg().is_empty() {
                    div { style: "color: #f87171; font-size: 12px; font-weight: 500; font-family: monospace;",
                        "{error_msg}"
                    }
                }

                div { style: "display: flex; justify-content: flex-end; gap: 8px; margin-top: 10px;",
                    button {
                        style: "padding: 6px 14px; background: transparent; border: 1px solid rgba(255,255,255,0.15); border-radius: 6px; color: #cbd5e1; cursor: pointer; hover:background: rgba(255,255,255,0.05);",
                        onclick: move |_| show.set(false),
                        "Cancel"
                    }
                    button {
                        style: "padding: 6px 14px; background: #78716c; border: none; border-radius: 6px; color: #fff; font-weight: 500; cursor: pointer; hover:background: #57534e;",
                        onclick: move |_| {
                            let parse_res = match value_type().as_str() {
                                "SZ" => Ok(RegistryValueData::String(data())),
                                "EXPAND_SZ" => Ok(RegistryValueData::ExpandString(data())),
                                "MULTI_SZ" => {
                                    let list = data().lines().map(|s| s.to_string()).collect();
                                    Ok(RegistryValueData::MultiString(list))
                                }
                                "DWORD" => parse_dword(&data()),
                                "QWORD" => parse_qword(&data()),
                                "BINARY" => parse_binary(&data()),
                                _ => Ok(RegistryValueData::None),
                            };
                            match parse_res {
                                Ok(parsed_data) => {
                                    on_create.call((name(), parsed_data));
                                    show.set(false);
                                }
                                Err(err) => {
                                    error_msg.set(err.to_string());
                                }
                            }
                        },
                        "Create"
                    }
                }
            }
        }
    }
}

#[allow(non_snake_case)]
#[component]
pub fn EditValueDialog(
    mut editing_value: Signal<Option<RegistryValue>>,
    mut edit_value_name: Signal<String>,
    mut edit_value_type: Signal<String>,
    mut edit_value_data: Signal<String>,
    on_save: EventHandler<(String, String, RegistryValueData)>,
) -> Element {
    let mut error_msg = use_signal(String::new);

    let val = match editing_value() {
        Some(v) => v,
        None => return rsx! {},
    };

    let original_name = val.name.clone();

    rsx! {
        div { style: "position: absolute; inset: 0; background: rgba(0,0,0,0.6); backdrop-filter: blur(4px); display: flex; align-items: center; justify-content: center; z-index: 100;",
            div { style: "background: #1e293b; border: 1px solid rgba(255,255,255,0.1); border-radius: 12px; padding: 20px; width: 440px; display: flex; flex-direction: column; gap: 12px; box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.5);",
                div { style: "font-size: 15px; font-weight: 600; color: #fff;", "Edit Registry Value" }

                div { style: "display: flex; flex-direction: column; gap: 4px;",
                    label { style: "font-size: 11px; color: #94a3b8; font-weight: 600;", "VALUE NAME" }
                    input {
                        class: "premium-input",
                        style: "padding: 8px 12px; font-size: 13px; border-radius: 6px; box-sizing: border-box;",
                        value: "{edit_value_name}",
                        oninput: move |e| edit_value_name.set(e.value()),
                    }
                }

                div { style: "display: flex; flex-direction: column; gap: 4px;",
                    label { style: "font-size: 11px; color: #94a3b8; font-weight: 600;", "VALUE TYPE" }
                    select {
                        class: "premium-select",
                        value: "{edit_value_type}",
                        onchange: move |e| {
                            edit_value_type.set(e.value());
                            error_msg.set(String::new());
                        },
                        option { value: "SZ", "REG_SZ (String)" }
                        option { value: "EXPAND_SZ", "REG_EXPAND_SZ (Expandable String)" }
                        option { value: "MULTI_SZ", "REG_MULTI_SZ (Multi String)" }
                        option { value: "DWORD", "REG_DWORD (32-bit Integer)" }
                        option { value: "QWORD", "REG_QWORD (64-bit Integer)" }
                        option { value: "BINARY", "REG_BINARY (Binary Bytes)" }
                        option { value: "NONE", "REG_NONE (None)" }
                    }
                }

                div { style: "display: flex; flex-direction: column; gap: 4px;",
                    label { style: "font-size: 11px; color: #94a3b8; font-weight: 600;",
                        "VALUE DATA"
                    }
                    textarea {
                        class: "premium-input premium-input-mono",
                        style: "padding: 8px 12px; font-size: 13px; height: 100px; border-radius: 6px; resize: none; box-sizing: border-box;",
                        value: "{edit_value_data}",
                        oninput: move |e| {
                            edit_value_data.set(e.value());
                            error_msg.set(String::new());
                        },
                    }
                }

                if !error_msg().is_empty() {
                    div { style: "color: #f87171; font-size: 12px; font-weight: 500; font-family: monospace;",
                        "{error_msg}"
                    }
                }

                div { style: "display: flex; justify-content: flex-end; gap: 8px; margin-top: 10px;",
                    button {
                        style: "padding: 6px 14px; background: transparent; border: 1px solid rgba(255,255,255,0.15); border-radius: 6px; color: #cbd5e1; cursor: pointer; hover:background: rgba(255,255,255,0.05);",
                        onclick: move |_| editing_value.set(None),
                        "Cancel"
                    }
                    button {
                        style: "padding: 6px 14px; background: #d97706; border: none; border-radius: 6px; color: #0b0f19; font-weight: 600; cursor: pointer; hover:background: #f59e0b;",
                        onclick: move |_| {
                            let parse_res = match edit_value_type().as_str() {
                                "SZ" => Ok(RegistryValueData::String(edit_value_data())),
                                "EXPAND_SZ" => Ok(RegistryValueData::ExpandString(edit_value_data())),
                                "MULTI_SZ" => {
                                    let list = edit_value_data().lines().map(|s| s.to_string()).collect();
                                    Ok(RegistryValueData::MultiString(list))
                                }
                                "DWORD" => parse_dword(&edit_value_data()),
                                "QWORD" => parse_qword(&edit_value_data()),
                                "BINARY" => parse_binary(&edit_value_data()),
                                _ => Ok(RegistryValueData::None),
                            };
                            match parse_res {
                                Ok(parsed_data) => {
                                    on_save.call((original_name.clone(), edit_value_name(), parsed_data));
                                    editing_value.set(None);
                                }
                                Err(err) => {
                                    error_msg.set(err.to_string());
                                }
                            }
                        },
                        "Save"
                    }
                }
            }
        }
    }
}

fn parse_dword(s: &str) -> Result<RegistryValueData, &'static str> {
    let s = s.trim();
    if s.is_empty() {
        return Err("Input is empty");
    }
    let val = if let Some(stripped) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u32::from_str_radix(stripped, 16).map_err(|_| "Invalid hex 32-bit integer")?
    } else if let Ok(val) = s.parse::<u32>() {
        val
    } else {
        u32::from_str_radix(s, 16).map_err(|_| "Invalid 32-bit unsigned integer (use decimal or hex, e.g. 25 or 0x19)")?
    };
    Ok(RegistryValueData::Dword(val))
}

fn parse_qword(s: &str) -> Result<RegistryValueData, &'static str> {
    let s = s.trim();
    if s.is_empty() {
        return Err("Input is empty");
    }
    let val = if let Some(stripped) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u64::from_str_radix(stripped, 16).map_err(|_| "Invalid hex 64-bit integer")?
    } else if let Ok(val) = s.parse::<u64>() {
        val
    } else {
        u64::from_str_radix(s, 16).map_err(|_| "Invalid 64-bit unsigned integer (use decimal or hex, e.g. 25 or 0x19)")?
    };
    Ok(RegistryValueData::Qword(val))
}

fn parse_binary(s: &str) -> Result<RegistryValueData, &'static str> {
    let mut cleaned = s.replace(' ', "").replace('\n', "").replace('\r', "").replace('\t', "");
    if cleaned.is_empty() {
        return Ok(RegistryValueData::Binary(Vec::new()));
    }
    if cleaned.len() % 2 != 0 {
        cleaned = format!("0{}", cleaned);
    }
    let mut bytes = Vec::new();
    let mut chars = cleaned.chars();
    while let (Some(c1), Some(c2)) = (chars.next(), chars.next()) {
        let byte_str = format!("{}{}", c1, c2);
        if let Ok(byte) = u8::from_str_radix(&byte_str, 16) {
            bytes.push(byte);
        } else {
            return Err("Invalid hex characters found in sequence");
        }
    }
    Ok(RegistryValueData::Binary(bytes))
}
