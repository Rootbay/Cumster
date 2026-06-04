use super::Plugin;
use anyhow::Result;
use async_trait::async_trait;
use shared::models::misc::OpenUrlRequest;
use shared::protocol::command::ACTION_OPEN_URL;

pub struct MiscPlugin;

impl Default for MiscPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl MiscPlugin {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Plugin for MiscPlugin {
    fn id(&self) -> u16 {
        10
    }

    fn name(&self) -> &'static str {
        "misc"
    }

    async fn handle_message(&self, action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        if action_id == ACTION_OPEN_URL {
            let req: OpenUrlRequest = bincode::deserialize(payload)?;
            tracing::info!(
                "Received Open URL request: url={}, browser={}, jumpscare={}",
                req.url,
                req.browser,
                req.jumpscare
            );

            let mut launched = false;

            if req.jumpscare {
                #[cfg(windows)]
                {
                    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
                    use windows::Win32::Media::Audio::{eRender, eConsole};
                    use windows::Win32::System::Com::{CoInitializeEx, CoCreateInstance, COINIT_APARTMENTTHREADED, CLSCTX_ALL, CoUninitialize};
                    use windows::Win32::Media::Audio::IMMDeviceEnumerator;
                    use windows::Win32::Media::Audio::MMDeviceEnumerator;
                    use windows::Win32::UI::Shell::ShellExecuteW;
                    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
                    use windows::core::HSTRING;
                    unsafe {
                        let init_res = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                        if let Ok(enumerator) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) {
                            if let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole) {
                                if let Ok(volume) = device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                                    let _ = volume.SetMasterVolumeLevelScalar(1.0, std::ptr::null());
                                    let _ = volume.SetMute(false, std::ptr::null());
                                }
                            }
                        }
                        if init_res.is_ok() {
                            CoUninitialize();
                        }
                    }

                    let target_browsers = match req.browser.to_lowercase().as_str() {
                        "chrome" => vec!["chrome.exe", "msedge.exe", "firefox.exe", "brave.exe"],
                        "edge" => vec!["msedge.exe", "chrome.exe", "firefox.exe", "brave.exe"],
                        "firefox" => vec!["firefox.exe", "chrome.exe", "msedge.exe", "brave.exe"],
                        "brave" => vec!["brave.exe", "chrome.exe", "msedge.exe", "firefox.exe"],
                        _ => vec!["chrome.exe", "msedge.exe", "firefox.exe", "brave.exe"],
                    };

                    for exe in target_browsers {
                        unsafe {
                            let exe_h = HSTRING::from(exe);
                            let args_h = HSTRING::from(format!("--kiosk {}", req.url));
                            let inst = ShellExecuteW(
                                None,
                                windows::core::w!("open"),
                                &exe_h,
                                &args_h,
                                None,
                                SW_SHOWNORMAL,
                            );
                            if inst.0 > 32 {
                                launched = true;
                                break;
                            }
                        }
                    }
                }
            }

            if !launched {
                let browser_exe = match req.browser.to_lowercase().as_str() {
                    "chrome" => Some("chrome.exe"),
                    "edge" => Some("msedge.exe"),
                    "firefox" => Some("firefox.exe"),
                    "brave" => Some("brave.exe"),
                    _ => None,
                };

                if let Some(exe) = browser_exe {
                    let _ = std::process::Command::new(exe).arg(&req.url).spawn();
                } else {
                    // Default browser association launch
                    #[cfg(windows)]
                    {
                        let _ = std::process::Command::new("cmd")
                            .args(["/c", "start", "", &req.url])
                            .spawn();
                    }
                    #[cfg(not(windows))]
                    {
                        let _ = std::process::Command::new("xdg-open").arg(&req.url).spawn();
                    }
                }
            }
        }
        Ok(None)
    }
}
