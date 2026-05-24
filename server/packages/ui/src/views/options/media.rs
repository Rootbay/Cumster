use dioxus::prelude::*;
use lucide_dioxus::{Volume2, VolumeX, Play, Monitor, Info, Mic, MicOff};
use shared::models::shell::ShellType;
use super::discovery::DISCOVERY_SCRIPT;

fn get_volume_script(level: i32) -> String {
    format!(r#"
$code = @"
using System;
using System.Runtime.InteropServices;
[Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IAudioEndpointVolume {{
    int RegisterControlChangeNotify(IntPtr pNotify);
    int UnregisterControlChangeNotify(IntPtr pNotify);
    int GetChannelCount(out uint pnChannelCount);
    int SetMasterVolumeLevel(float fLevelDB, ref Guid pguidEventContext);
    int SetMasterVolumeLevelScalar(float fLevel, ref Guid pguidEventContext);
    int GetMasterVolumeLevel(out float pfLevelDB);
    int GetMasterVolumeLevelScalar(out float pfLevel);
    int SetChannelVolumeLevel(uint nChannel, float fLevelDB, ref Guid pguidEventContext);
    int GetChannelVolumeLevel(uint nChannel, out float pfLevelDB);
    int SetMute([MarshalAs(UnmanagedType.Bool)] bool bMute, ref Guid pguidEventContext);
    int GetMute([MarshalAs(UnmanagedType.Bool)] out bool pbMute);
}}
[Guid("D66606E7-27D4-4E3F-86D0-AF487C9164D7"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDevice {{
    int Activate(ref Guid iid, int dwClsCtx, IntPtr pActivationParams, [MarshalAs(UnmanagedType.IUnknown)] out object ppInterface);
}}
[Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDeviceEnumerator {{
    int EnumAudioEndpoints(int dataFlow, int dwStateMask, out IntPtr ppDevices);
    int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice ppDevice);
}}
[ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class MMDeviceEnumeratorCom {{ }}
public class AudioCtrl {{
    public static void SetVolume(int dataFlow, int level) {{
        IMMDeviceEnumerator enumerator = null;
        IMMDevice dev = null;
        object epvObj = null;
        try {{
            enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorCom();
            enumerator.GetDefaultAudioEndpoint(dataFlow, 0, out dev);
            Guid iid = new Guid("5CDF2C82-841E-4546-9722-0CF74078229A");
            dev.Activate(ref iid, 23, IntPtr.Zero, out epvObj);
            IAudioEndpointVolume epv = (IAudioEndpointVolume)epvObj;
            Guid eventContext = Guid.Empty;
            epv.SetMasterVolumeLevelScalar((float)level / 100f, ref eventContext);
        }} catch {{}}
        finally {{
            if (epvObj != null) Marshal.ReleaseComObject(epvObj);
            if (dev != null) Marshal.ReleaseComObject(dev);
            if (enumerator != null) Marshal.ReleaseComObject(enumerator);
        }}
    }}
    public static void SetMute(int dataFlow, bool mute) {{
        IMMDeviceEnumerator enumerator = null;
        IMMDevice dev = null;
        object epvObj = null;
        try {{
            enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorCom();
            enumerator.GetDefaultAudioEndpoint(dataFlow, 0, out dev);
            Guid iid = new Guid("5CDF2C82-841E-4546-9722-0CF74078229A");
            dev.Activate(ref iid, 23, IntPtr.Zero, out epvObj);
            IAudioEndpointVolume epv = (IAudioEndpointVolume)epvObj;
            Guid eventContext = Guid.Empty;
            epv.SetMute(mute, ref eventContext);
        }} catch {{}}
        finally {{
            if (epvObj != null) Marshal.ReleaseComObject(epvObj);
            if (dev != null) Marshal.ReleaseComObject(dev);
            if (enumerator != null) Marshal.ReleaseComObject(enumerator);
        }}
    }}
}}
"@
$type = [AudioCtrl] -as [type]
if (-not $type) {{
    Add-Type -TypeDefinition $code -ErrorAction SilentlyContinue
}}
[AudioCtrl]::SetVolume(0, {})
{}
"#, level, DISCOVERY_SCRIPT)
}

fn get_mute_script(mute: bool) -> String {
    format!(r#"
$code = @"
using System;
using System.Runtime.InteropServices;
[Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IAudioEndpointVolume {{
    int RegisterControlChangeNotify(IntPtr pNotify);
    int UnregisterControlChangeNotify(IntPtr pNotify);
    int GetChannelCount(out uint pnChannelCount);
    int SetMasterVolumeLevel(float fLevelDB, ref Guid pguidEventContext);
    int SetMasterVolumeLevelScalar(float fLevel, ref Guid pguidEventContext);
    int GetMasterVolumeLevel(out float pfLevelDB);
    int GetMasterVolumeLevelScalar(out float pfLevel);
    int SetChannelVolumeLevel(uint nChannel, float fLevelDB, ref Guid pguidEventContext);
    int GetChannelVolumeLevel(uint nChannel, out float pfLevelDB);
    int SetMute([MarshalAs(UnmanagedType.Bool)] bool bMute, ref Guid pguidEventContext);
    int GetMute([MarshalAs(UnmanagedType.Bool)] out bool pbMute);
}}
[Guid("D66606E7-27D4-4E3F-86D0-AF487C9164D7"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDevice {{
    int Activate(ref Guid iid, int dwClsCtx, IntPtr pActivationParams, [MarshalAs(UnmanagedType.IUnknown)] out object ppInterface);
}}
[Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDeviceEnumerator {{
    int EnumAudioEndpoints(int dataFlow, int dwStateMask, out IntPtr ppDevices);
    int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice ppDevice);
}}
[ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class MMDeviceEnumeratorCom {{ }}
public class AudioCtrl {{
    public static void SetVolume(int dataFlow, int level) {{
        IMMDeviceEnumerator enumerator = null;
        IMMDevice dev = null;
        object epvObj = null;
        try {{
            enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorCom();
            enumerator.GetDefaultAudioEndpoint(dataFlow, 0, out dev);
            Guid iid = new Guid("5CDF2C82-841E-4546-9722-0CF74078229A");
            dev.Activate(ref iid, 23, IntPtr.Zero, out epvObj);
            IAudioEndpointVolume epv = (IAudioEndpointVolume)epvObj;
            Guid eventContext = Guid.Empty;
            epv.SetMasterVolumeLevelScalar((float)level / 100f, ref eventContext);
        }} catch {{}}
        finally {{
            if (epvObj != null) Marshal.ReleaseComObject(epvObj);
            if (dev != null) Marshal.ReleaseComObject(dev);
            if (enumerator != null) Marshal.ReleaseComObject(enumerator);
        }}
    }}
    public static void SetMute(int dataFlow, bool mute) {{
        IMMDeviceEnumerator enumerator = null;
        IMMDevice dev = null;
        object epvObj = null;
        try {{
            enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorCom();
            enumerator.GetDefaultAudioEndpoint(dataFlow, 0, out dev);
            Guid iid = new Guid("5CDF2C82-841E-4546-9722-0CF74078229A");
            dev.Activate(ref iid, 23, IntPtr.Zero, out epvObj);
            IAudioEndpointVolume epv = (IAudioEndpointVolume)epvObj;
            Guid eventContext = Guid.Empty;
            epv.SetMute(mute, ref eventContext);
        }} catch {{}}
        finally {{
            if (epvObj != null) Marshal.ReleaseComObject(epvObj);
            if (dev != null) Marshal.ReleaseComObject(dev);
            if (enumerator != null) Marshal.ReleaseComObject(enumerator);
        }}
    }}
}}
"@
$type = [AudioCtrl] -as [type]
if (-not $type) {{
    Add-Type -TypeDefinition $code -ErrorAction SilentlyContinue
}}
[AudioCtrl]::SetMute(0, {})
{}
"#, if mute { "$true" } else { "$false" }, DISCOVERY_SCRIPT)
}

fn get_mic_volume_script(level: i32) -> String {
    format!(r#"
$code = @"
using System;
using System.Runtime.InteropServices;
[Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IAudioEndpointVolume {{
    int RegisterControlChangeNotify(IntPtr pNotify);
    int UnregisterControlChangeNotify(IntPtr pNotify);
    int GetChannelCount(out uint pnChannelCount);
    int SetMasterVolumeLevel(float fLevelDB, ref Guid pguidEventContext);
    int SetMasterVolumeLevelScalar(float fLevel, ref Guid pguidEventContext);
    int GetMasterVolumeLevel(out float pfLevelDB);
    int GetMasterVolumeLevelScalar(out float pfLevel);
    int SetChannelVolumeLevel(uint nChannel, float fLevelDB, ref Guid pguidEventContext);
    int GetChannelVolumeLevel(uint nChannel, out float pfLevelDB);
    int SetMute([MarshalAs(UnmanagedType.Bool)] bool bMute, ref Guid pguidEventContext);
    int GetMute([MarshalAs(UnmanagedType.Bool)] out bool pbMute);
}}
[Guid("D66606E7-27D4-4E3F-86D0-AF487C9164D7"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDevice {{
    int Activate(ref Guid iid, int dwClsCtx, IntPtr pActivationParams, [MarshalAs(UnmanagedType.IUnknown)] out object ppInterface);
}}
[Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDeviceEnumerator {{
    int EnumAudioEndpoints(int dataFlow, int dwStateMask, out IntPtr ppDevices);
    int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice ppDevice);
}}
[ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class MMDeviceEnumeratorCom {{ }}
public class AudioCtrl {{
    public static void SetVolume(int dataFlow, int level) {{
        IMMDeviceEnumerator enumerator = null;
        IMMDevice dev = null;
        object epvObj = null;
        try {{
            enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorCom();
            enumerator.GetDefaultAudioEndpoint(dataFlow, 0, out dev);
            Guid iid = new Guid("5CDF2C82-841E-4546-9722-0CF74078229A");
            dev.Activate(ref iid, 23, IntPtr.Zero, out epvObj);
            IAudioEndpointVolume epv = (IAudioEndpointVolume)epvObj;
            Guid eventContext = Guid.Empty;
            epv.SetMasterVolumeLevelScalar((float)level / 100f, ref eventContext);
        }} catch {{}}
        finally {{
            if (epvObj != null) Marshal.ReleaseComObject(epvObj);
            if (dev != null) Marshal.ReleaseComObject(dev);
            if (enumerator != null) Marshal.ReleaseComObject(enumerator);
        }}
    }}
    public static void SetMute(int dataFlow, bool mute) {{
        IMMDeviceEnumerator enumerator = null;
        IMMDevice dev = null;
        object epvObj = null;
        try {{
            enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorCom();
            enumerator.GetDefaultAudioEndpoint(dataFlow, 0, out dev);
            Guid iid = new Guid("5CDF2C82-841E-4546-9722-0CF74078229A");
            dev.Activate(ref iid, 23, IntPtr.Zero, out epvObj);
            IAudioEndpointVolume epv = (IAudioEndpointVolume)epvObj;
            Guid eventContext = Guid.Empty;
            epv.SetMute(mute, ref eventContext);
        }} catch {{}}
        finally {{
            if (epvObj != null) Marshal.ReleaseComObject(epvObj);
            if (dev != null) Marshal.ReleaseComObject(dev);
            if (enumerator != null) Marshal.ReleaseComObject(enumerator);
        }}
    }}
}}
"@
$type = [AudioCtrl] -as [type]
if (-not $type) {{
    Add-Type -TypeDefinition $code -ErrorAction SilentlyContinue
}}
[AudioCtrl]::SetVolume(1, {})
{}
"#, level, DISCOVERY_SCRIPT)
}

fn get_mic_mute_script(mute: bool) -> String {
    format!(r#"
$code = @"
using System;
using System.Runtime.InteropServices;
[Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IAudioEndpointVolume {{
    int RegisterControlChangeNotify(IntPtr pNotify);
    int UnregisterControlChangeNotify(IntPtr pNotify);
    int GetChannelCount(out uint pnChannelCount);
    int SetMasterVolumeLevel(float fLevelDB, ref Guid pguidEventContext);
    int SetMasterVolumeLevelScalar(float fLevel, ref Guid pguidEventContext);
    int GetMasterVolumeLevel(out float pfLevelDB);
    int GetMasterVolumeLevelScalar(out float pfLevel);
    int SetChannelVolumeLevel(uint nChannel, float fLevelDB, ref Guid pguidEventContext);
    int GetChannelVolumeLevel(uint nChannel, out float pfLevelDB);
    int SetMute([MarshalAs(UnmanagedType.Bool)] bool bMute, ref Guid pguidEventContext);
    int GetMute([MarshalAs(UnmanagedType.Bool)] out bool pbMute);
}}
[Guid("D66606E7-27D4-4E3F-86D0-AF487C9164D7"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDevice {{
    int Activate(ref Guid iid, int dwClsCtx, IntPtr pActivationParams, [MarshalAs(UnmanagedType.IUnknown)] out object ppInterface);
}}
[Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IMMDeviceEnumerator {{
    int EnumAudioEndpoints(int dataFlow, int dwStateMask, out IntPtr ppDevices);
    int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice ppDevice);
}}
[ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class MMDeviceEnumeratorCom {{ }}
public class AudioCtrl {{
    public static void SetVolume(int dataFlow, int level) {{
        IMMDeviceEnumerator enumerator = null;
        IMMDevice dev = null;
        object epvObj = null;
        try {{
            enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorCom();
            enumerator.GetDefaultAudioEndpoint(dataFlow, 0, out dev);
            Guid iid = new Guid("5CDF2C82-841E-4546-9722-0CF74078229A");
            dev.Activate(ref iid, 23, IntPtr.Zero, out epvObj);
            IAudioEndpointVolume epv = (IAudioEndpointVolume)epvObj;
            Guid eventContext = Guid.Empty;
            epv.SetMasterVolumeLevelScalar((float)level / 100f, ref eventContext);
        }} catch {{}}
        finally {{
            if (epvObj != null) Marshal.ReleaseComObject(epvObj);
            if (dev != null) Marshal.ReleaseComObject(dev);
            if (enumerator != null) Marshal.ReleaseComObject(enumerator);
        }}
    }}
    public static void SetMute(int dataFlow, bool mute) {{
        IMMDeviceEnumerator enumerator = null;
        IMMDevice dev = null;
        object epvObj = null;
        try {{
            enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorCom();
            enumerator.GetDefaultAudioEndpoint(dataFlow, 0, out dev);
            Guid iid = new Guid("5CDF2C82-841E-4546-9722-0CF74078229A");
            dev.Activate(ref iid, 23, IntPtr.Zero, out epvObj);
            IAudioEndpointVolume epv = (IAudioEndpointVolume)epvObj;
            Guid eventContext = Guid.Empty;
            epv.SetMute(mute, ref eventContext);
        }} catch {{}}
        finally {{
            if (epvObj != null) Marshal.ReleaseComObject(epvObj);
            if (dev != null) Marshal.ReleaseComObject(dev);
            if (enumerator != null) Marshal.ReleaseComObject(enumerator);
        }}
    }}
}}
"@
$type = [AudioCtrl] -as [type]
if (-not $type) {{
    Add-Type -TypeDefinition $code -ErrorAction SilentlyContinue
}}
[AudioCtrl]::SetMute(1, {})
{}
"#, if mute { "$true" } else { "$false" }, DISCOVERY_SCRIPT)
}

fn get_set_wallpaper_script(url: &str) -> String {
    format!(r#"
$url = '{}'
$temp = [System.IO.Path]::GetTempFileName() + '.jpg'
try {{
    [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -Uri $url -OutFile $temp -UseBasicParsing
    $code = @"
    using System.Runtime.InteropServices;
    public class Wallpaper {{
        [DllImport("user32.dll", CharSet = CharSet.Auto)]
        public static extern int SystemParametersInfo(int uAction, int uParam, string lpvParam, int fuWinIni);
    }}
"@
    $type = [Wallpaper] -as [type]
    if (-not $type) {{
        Add-Type -TypeDefinition $code -ErrorAction SilentlyContinue
    }}
    [Wallpaper]::SystemParametersInfo(20, 0, $temp, 3)
    Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop\' -Name Wallpaper -Value $temp
    Write-Output $temp
}} catch {{
    Write-Error $_.Exception.Message
}}
{}
"#, url, DISCOVERY_SCRIPT)
}

fn get_remove_wallpaper_script() -> String {
    format!(r#"
$code = @"
using System.Runtime.InteropServices;
public class Wallpaper {{
    [DllImport("user32.dll", CharSet = CharSet.Auto)]
    public static extern int SystemParametersInfo(int uAction, int uParam, string lpvParam, int fuWinIni);
}}
"@
$type = [Wallpaper] -as [type]
if (-not $type) {{
    Add-Type -TypeDefinition $code -ErrorAction SilentlyContinue
}}
[Wallpaper]::SystemParametersInfo(20, 0, "", 3)
Remove-ItemProperty -Path 'HKCU:\Control Panel\Desktop\' -Name Wallpaper -ErrorAction SilentlyContinue
{}
"#, DISCOVERY_SCRIPT)
}

#[component]
pub fn MediaTab(
    hwid: String,
    volume_pct: Signal<i32>,
    is_muted: Signal<bool>,
    mic_volume_pct: Signal<i32>,
    mic_is_muted: Signal<bool>,
    audio_url: Signal<String>,
    audio_repeat: Signal<bool>,
    audio_playing: Signal<bool>,
    background_url: Signal<String>,
    background_status: Signal<String>,
    on_dispatch_cmd: EventHandler<(ShellType, String)>,
) -> Element {
    let mut tts_text = use_signal(|| "Hello from Operator".to_string());
    rsx! {
        h3 { style: "margin: 0 0 1rem 0; font-size: 1.1rem; font-weight: 600; color: #f8fafc; border-bottom: 1px solid rgba(255, 255, 255, 0.05); padding-bottom: 0.4rem;",
            "Audio & Media Configuration"
        }

        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",

            // Row 1: System Volume
            div { style: "display: flex; align-items: center; justify-content: space-between; padding: 0.75rem 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 8px;",
                div { style: "display: flex; align-items: center; gap: 10px; flex: 1;",
                    span { style: "color: #d97706; display: flex;",
                        Volume2 { size: 16 }
                    }
                    span { style: "font-size: 0.88rem; font-weight: 500; color: #f1f5f9; min-width: 90px;",
                        "Host Volume"
                    }
                    span {
                        style: "color: #475569; cursor: help; display: flex; transition: color 0.15s; hover:color: #94a3b8;",
                        title: "Remotely adjust or completely mute the target client audio system.",
                        Info { size: 14 }
                    }
                    span { style: "font-size: 0.75rem; color: #64748b; margin-left: 8px; min-width: 35px;",
                        "{volume_pct}%"
                    }
                    input {
                        r#type: "range",
                        min: "0",
                        max: "100",
                        value: "{volume_pct}",
                        style: "width: 140px; height: 4px; cursor: pointer;",
                        oninput: move |e| {
                            if let Ok(val) = e.value().parse::<i32>() {
                                volume_pct.set(val);
                                is_muted.set(false);
                            }
                        },
                        onchange: move |e| {
                            if let Ok(val) = e.value().parse::<i32>() {
                                on_dispatch_cmd.call((ShellType::Powershell, get_volume_script(val)));
                            }
                        },
                    }
                }
                button {
                    style: format!(
                        "padding: 0.35rem 0.8rem; border-radius: 6px; border: none; font-size: 0.78rem; font-weight: 600; cursor: pointer; display: flex; align-items: center; gap: 4px; transition: background 0.15s; {}",
                        if is_muted() {
                            "background: #dc2626; color: white;"
                        } else {
                            "background: rgba(255,255,255,0.04); color: #94a3b8; border: 1px solid rgba(255,255,255,0.05);"
                        },
                    ),
                    onclick: move |_| {
                        let next_val = !is_muted();
                        is_muted.set(next_val);
                        on_dispatch_cmd.call((ShellType::Powershell, get_mute_script(next_val)));
                    },
                    VolumeX { size: 12 }
                    if is_muted() {
                        "MUTED"
                    } else {
                        "MUTE"
                    }
                }
            }

            // Row 1b: Microphone Volume & Mute
            div { style: "display: flex; align-items: center; justify-content: space-between; padding: 0.75rem 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 8px;",
                div { style: "display: flex; align-items: center; gap: 10px; flex: 1;",
                    span { style: "color: #d97706; display: flex;",
                        Mic { size: 16 }
                    }
                    span { style: "font-size: 0.88rem; font-weight: 500; color: #f1f5f9; min-width: 90px;",
                        "Host Mic"
                    }
                    span {
                        style: "color: #475569; cursor: help; display: flex; transition: color 0.15s; hover:color: #94a3b8;",
                        title: "Remotely adjust or completely mute/silence the target client microphone input.",
                        Info { size: 14 }
                    }
                    span { style: "font-size: 0.75rem; color: #64748b; margin-left: 8px; min-width: 35px;",
                        "{mic_volume_pct}%"
                    }
                    input {
                        r#type: "range",
                        min: "0",
                        max: "100",
                        value: "{mic_volume_pct}",
                        style: "width: 140px; height: 4px; cursor: pointer;",
                        oninput: move |e| {
                            if let Ok(val) = e.value().parse::<i32>() {
                                mic_volume_pct.set(val);
                                mic_is_muted.set(false);
                            }
                        },
                        onchange: move |e| {
                            if let Ok(val) = e.value().parse::<i32>() {
                                on_dispatch_cmd.call((ShellType::Powershell, get_mic_volume_script(val)));
                            }
                        },
                    }
                }
                button {
                    style: format!(
                        "padding: 0.35rem 0.8rem; border-radius: 6px; border: none; font-size: 0.78rem; font-weight: 600; cursor: pointer; display: flex; align-items: center; gap: 4px; transition: background 0.15s; {}",
                        if mic_is_muted() {
                            "background: #dc2626; color: white;"
                        } else {
                            "background: rgba(255,255,255,0.04); color: #94a3b8; border: 1px solid rgba(255,255,255,0.05);"
                        },
                    ),
                    onclick: move |_| {
                        let next_val = !mic_is_muted();
                        mic_is_muted.set(next_val);
                        on_dispatch_cmd.call((ShellType::Powershell, get_mic_mute_script(next_val)));
                    },
                    if mic_is_muted() {
                        MicOff { size: 12 }
                    } else {
                        Mic { size: 12 }
                    }
                    if mic_is_muted() { "MUTED" } else { "MUTE" }
                }
            }

            // Row 2: Sound Playback
            div { style: "display: flex; flex-direction: column; gap: 8px; padding: 0.75rem 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 8px;",
                div { style: "display: flex; align-items: center; justify-content: space-between;",
                    div { style: "display: flex; align-items: center; gap: 10px;",
                        span { style: "color: #d97706; display: flex;",
                            Volume2 { size: 16 }
                        }
                        span { style: "font-size: 0.88rem; font-weight: 500; color: #f1f5f9;",
                            "Sound Playback Trigger"
                        }
                        span {
                            style: "color: #475569; cursor: help; display: flex; transition: color 0.15s; hover:color: #94a3b8;",
                            title: "Stream and play a public audio file (WAV/MP3) on target host speakers.",
                            Info { size: 14 }
                        }
                    }
                    div { style: "display: flex; align-items: center; gap: 12px;",
                        div { style: "display: flex; align-items: center; gap: 8px;",
                            label { class: "switch-container",
                                input {
                                    r#type: "checkbox",
                                    id: "audio_loop_opt",
                                    class: "switch-input",
                                    checked: audio_repeat(),
                                    onchange: move |_| audio_repeat.set(!audio_repeat()),
                                }
                                span { class: "switch-track",
                                    span { class: "switch-thumb" }
                                }
                            }
                            label {
                                r#for: "audio_loop_opt",
                                style: "font-size: 0.78rem; color: #94a3b8; cursor: pointer; user-select: none;",
                                "Repeat"
                            }
                        }
                        button {
                            style: format!(
                                "display: inline-flex; align-items: center; gap: 4px; padding: 0.35rem 1rem; border-radius: 6px; border: none; font-size: 0.78rem; font-weight: 600; cursor: pointer; transition: all 0.15s; {}",
                                if audio_playing() {
                                    "background: #dc2626; color: white;"
                                } else {
                                    "background: #d97706; color: white;"
                                },
                            ),
                            onclick: move |_| {
                                let next_val = !audio_playing();
                                audio_playing.set(next_val);
                                if next_val {
                                    let url = audio_url();
                                    let repeat = if audio_repeat() { "true" } else { "false" };
                                    let cmd = format!(
                                        "Start-Process powershell -ArgumentList \"-STA -WindowStyle Hidden -Command \\\"#CumsterSound; Add-Type -AssemblyName PresentationCore; $p = New-Object System.Windows.Media.MediaPlayer; $p.Open((New-Object System.Uri('{}'))); $p.Play(); if ('{}' -eq 'true') {{ $p.MediaEnded += {{ $p.Position = [System.TimeSpan]::Zero; $p.Play() }} }}; while ($true) {{ Start-Sleep -Seconds 1 }}\\\"\"",
                                        url,
                                        repeat,
                                    );
                                    on_dispatch_cmd.call((ShellType::Powershell, cmd));
                                } else {
                                    let cmd = "(Get-CimInstance Win32_Process -Filter \"Name = 'powershell.exe'\" -ErrorAction SilentlyContinue) | Where-Object { $_.CommandLine -like '*CumsterSound*' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }";
                                    on_dispatch_cmd.call((ShellType::Powershell, cmd.to_string()));
                                }
                            },
                            Play { size: 12 }
                            if audio_playing() {
                                "Stop Play"
                            } else {
                                "Play Sound"
                            }
                        }
                    }
                }
                div { style: "display: flex; gap: 8px;",
                    input {
                        r#type: "text",
                        class: "premium-input",
                        placeholder: "Input public audio WAV/MP3 URL...",
                        style: "flex: 1; padding: 0.4rem 0.6rem; font-size: 0.78rem; border-radius: 6px; box-sizing: border-box;",
                        value: "{audio_url}",
                        oninput: move |e| audio_url.set(e.value()),
                    }
                }
            }

            // Row 3: Wallpaper changer
            div { style: "display: flex; flex-direction: column; gap: 8px; padding: 0.75rem 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 8px;",
                div { style: "display: flex; align-items: center; justify-content: space-between;",
                    div { style: "display: flex; align-items: center; gap: 10px;",
                        span { style: "color: #d97706; display: flex;",
                            Monitor { size: 16 }
                        }
                        span { style: "font-size: 0.88rem; font-weight: 500; color: #f1f5f9;",
                            "Desktop Wallpaper Changer"
                        }
                        span {
                            style: "color: #475569; cursor: help; display: flex; transition: color 0.15s; hover:color: #94a3b8;",
                            title: "Remotely get, set or wipe the target desktop wallpaper background.",
                            Info { size: 14 }
                        }
                        span { style: "font-size: 0.75rem; color: #64748b; margin-left: 8px; font-family: monospace; max-width: 180px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                            "({background_status})"
                        }
                    }
                    div { style: "display: flex; gap: 6px;",
                        button {
                            style: "padding: 0.35rem 0.75rem; border: 1px solid rgba(255,255,255,0.05); border-radius: 6px; background: rgba(255,255,255,0.02); color: #94a3b8; font-size: 0.78rem; cursor: pointer; transition: background 0.15s; hover:background: rgba(255,255,255,0.05);",
                            onclick: move |_| {
                                background_status.set("Getting Current Wallpaper...".to_string());
                                let cmd = "Get-ItemProperty -Path 'HKCU:\\Control Panel\\Desktop\\' -Name Wallpaper | Select-Object -ExpandProperty Wallpaper";
                                on_dispatch_cmd.call((ShellType::Powershell, cmd.to_string()));
                            },
                            "Get Current"
                        }
                        button {
                            style: "padding: 0.35rem 0.75rem; border: none; border-radius: 6px; background: #d97706; color: white; font-size: 0.78rem; font-weight: 600; cursor: pointer; transition: background 0.15s; hover:background: #b45309;",
                            onclick: move |_| {
                                background_status.set("Downloading & setting wallpaper...".to_string());
                                on_dispatch_cmd
                                    .call((ShellType::Powershell, get_set_wallpaper_script(&background_url())));
                            },
                            "Set Wallpaper"
                        }
                        button {
                            style: "padding: 0.35rem 0.75rem; border: 1px solid rgba(239, 68, 68, 0.2); border-radius: 6px; background: rgba(239, 68, 68, 0.08); color: #ef4444; font-size: 0.78rem; cursor: pointer; transition: background 0.15s; hover:background: rgba(239, 68, 68, 0.15);",
                            onclick: move |_| {
                                background_status.set("Removing wallpaper...".to_string());
                                on_dispatch_cmd.call((ShellType::Powershell, get_remove_wallpaper_script()));
                            },
                            "Remove"
                        }
                    }
                }
                div { style: "display: flex; gap: 8px;",
                    input {
                        r#type: "text",
                        class: "premium-input",
                        placeholder: "Input public image URL (JPG/PNG)...",
                        style: "flex: 1; padding: 0.4rem 0.6rem; font-size: 0.78rem; border-radius: 6px; box-sizing: border-box;",
                        value: "{background_url}",
                        oninput: move |e| background_url.set(e.value()),
                    }
                }
            }

            // Row 4: Text-To-Speech (TTS) Voice Trigger
            div { style: "display: flex; flex-direction: column; gap: 8px; padding: 0.75rem 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 8px;",
                div { style: "display: flex; align-items: center; justify-content: space-between;",
                    div { style: "display: flex; align-items: center; gap: 10px;",
                        span { style: "color: #d97706; display: flex;",
                            Volume2 { size: 16 }
                        }
                        span { style: "font-size: 0.88rem; font-weight: 500; color: #f1f5f9;",
                            "Text-To-Speech Voice"
                        }
                        span {
                            style: "color: #475569; cursor: help; display: flex; transition: color 0.15s; hover:color: #94a3b8;",
                            title: "Remotely make the target system read a custom message aloud using the built-in Windows SAPI voice engine.",
                            Info { size: 14 }
                        }
                    }
                    button {
                        style: "padding: 0.35rem 1rem; border-radius: 6px; border: none; background: #d97706; color: white; font-size: 0.78rem; font-weight: 600; cursor: pointer; transition: background 0.15s; hover:background: #b45309;",
                        onclick: move |_| {
                            let text = tts_text();
                            let sanitized = text.replace("'", "''");
                            let cmd = format!("(New-Object -ComObject SAPI.SpVoice).Speak('{}')", sanitized);
                            on_dispatch_cmd.call((ShellType::Powershell, cmd));
                        },
                        "Speak"
                    }
                }
                div { style: "display: flex; gap: 8px;",
                    input {
                        r#type: "text",
                        class: "premium-input",
                        placeholder: "Type a message for target to speak aloud...",
                        style: "flex: 1; padding: 0.4rem 0.6rem; font-size: 0.78rem; border-radius: 6px; box-sizing: border-box;",
                        value: "{tts_text}",
                        oninput: move |e| tts_text.set(e.value()),
                    }
                }
            }
        }
    }
}
