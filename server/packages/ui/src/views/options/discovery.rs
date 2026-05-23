pub const DISCOVERY_SCRIPT: &str = r#"
$out = @{}
try {
    $svc = Get-Service -Name wuauserv -ErrorAction SilentlyContinue
    $out["updates"] = ($svc.StartType -ne "Disabled")
} catch { $out["updates"] = $true }

try {
    $type = [Win32.Win32KB] -as [type]
    if (-not $type) {
        $sig = '[DllImport("user32.dll")] public static extern short GetKeyState(int nVirtKey);'
        $type = Add-Type -MemberDefinition $sig -Name "Win32KB" -Namespace "Win32" -Passthru -ErrorAction SilentlyContinue
    }
    if ($type) {
        $state = $type::GetKeyState(0x14)
        $out["capslock"] = ($state -band 0x1) -eq 1
    } else {
        $out["capslock"] = [System.Console]::CapsLock
    }
} catch {
    try {
        $out["capslock"] = [System.Console]::CapsLock
    } catch {
        $out["capslock"] = $false
    }
}

try {
    $code = @"
    using System;
    using System.Runtime.InteropServices;
    [Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioEndpointVolume {
        int RegisterControlChangeNotify(IntPtr pNotify); int UnregisterControlChangeNotify(IntPtr pNotify);
        int GetChannelCount(out uint pnChannelCount);
        int SetMasterVolumeLevel(float fLevelDB, ref Guid pguidEventContext);
        int SetMasterVolumeLevelScalar(float fLevel, ref Guid pguidEventContext);
        int GetMasterVolumeLevel(out float pfLevelDB);
        int GetMasterVolumeLevelScalar(out float pfLevel);
        int SetChannelVolumeLevel(uint nChannel, float fLevelDB, ref Guid pguidEventContext);
        int GetChannelVolumeLevel(uint nChannel, out float pfLevelDB);
        int SetMute([MarshalAs(UnmanagedType.Bool)] bool bMute, ref Guid pguidEventContext);
        int GetMute([MarshalAs(UnmanagedType.Bool)] out bool pbMute);
    }
    [Guid("D66606E7-27D4-4E3F-86D0-AF487C9164D7"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDevice {
        int Activate(ref Guid iid, int dwClsCtx, IntPtr pActivationParams, [MarshalAs(UnmanagedType.IUnknown)] out object ppInterface);
    }
    [Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDeviceEnumerator {
        int EnumAudioEndpoints(int dataFlow, int dwStateMask, out IntPtr ppDevices);
        int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice ppDevice);
    }
    [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class MMDeviceEnumeratorCom { }
    public class VolumeCtrl {
        public static string GetVolumeState() {
            try {
                IMMDeviceEnumerator enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorCom();
                IMMDevice dev = null;
                enumerator.GetDefaultAudioEndpoint(0, 0, out dev);
                object epvObj = null;
                Guid iid = new Guid("5CDF2C82-841E-4546-9722-0CF74078229A");
                dev.Activate(ref iid, 23, IntPtr.Zero, out epvObj);
                IAudioEndpointVolume epv = (IAudioEndpointVolume)epvObj;
                float vol = 0f;
                epv.GetMasterVolumeLevelScalar(out vol);
                bool mute = false;
                epv.GetMute(out mute);
                return ((int)(vol * 100)) + ";" + mute;
            } catch { return "70;False"; }
        }
    }
"@
    Add-Type -TypeDefinition $code -ErrorAction SilentlyContinue
    $volState = [VolumeCtrl]::GetVolumeState()
    $out["volume"] = [int]($volState.Split(';')[0])
    $out["mute"] = [System.Convert]::ToBoolean($volState.Split(';')[1])
} catch {
    $out["volume"] = 70
    $out["mute"] = $false
}

try {
    $wp = Get-ItemProperty -Path 'HKCU:\Control Panel\Desktop\' -Name Wallpaper -ErrorAction SilentlyContinue
    $out["wallpaper"] = $wp.Wallpaper
} catch { $out["wallpaper"] = "" }

try {
    $bt = Get-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name EnableBalloonTips -ErrorAction SilentlyContinue
    if ($null -eq $bt -or $null -eq $bt.EnableBalloonTips) {
        $out["balloontips"] = $true
    } else {
        $out["balloontips"] = ($bt.EnableBalloonTips -ne 0)
    }
} catch { $out["balloontips"] = $true }

Write-Output "CUMSTER_DISCOVERY_RESULT:$($out | ConvertTo-Json -Compress)"
"#;
