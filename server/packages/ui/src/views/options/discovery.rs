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
    public class AudioCtrl {
        public static string GetAudioState() {
            int renderVol = 70;
            bool renderMute = false;
            int captureVol = 50;
            bool captureMute = false;
            IMMDeviceEnumerator enumerator = null;
            IMMDevice renderDev = null;
            IMMDevice captureDev = null;
            object renderEpv = null;
            object captureEpv = null;
            try {
                enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorCom();
                Guid iid = new Guid("5CDF2C82-841E-4546-9722-0CF74078229A");
                try {
                    enumerator.GetDefaultAudioEndpoint(0, 0, out renderDev);
                    renderDev.Activate(ref iid, 23, IntPtr.Zero, out renderEpv);
                    IAudioEndpointVolume epv = (IAudioEndpointVolume)renderEpv;
                    float vol = 0f;
                    epv.GetMasterVolumeLevelScalar(out vol);
                    renderVol = (int)(vol * 100);
                    epv.GetMute(out renderMute);
                } catch {}
                try {
                    enumerator.GetDefaultAudioEndpoint(1, 0, out captureDev);
                    captureDev.Activate(ref iid, 23, IntPtr.Zero, out captureEpv);
                    IAudioEndpointVolume epv = (IAudioEndpointVolume)captureEpv;
                    float vol = 0f;
                    epv.GetMasterVolumeLevelScalar(out vol);
                    captureVol = (int)(vol * 100);
                    epv.GetMute(out captureMute);
                } catch {}
            } catch {}
            finally {
                if (renderEpv != null) Marshal.ReleaseComObject(renderEpv);
                if (renderDev != null) Marshal.ReleaseComObject(renderDev);
                if (captureEpv != null) Marshal.ReleaseComObject(captureEpv);
                if (captureDev != null) Marshal.ReleaseComObject(captureDev);
                if (enumerator != null) Marshal.ReleaseComObject(enumerator);
            }
            return renderVol + ";" + renderMute + ";" + captureVol + ";" + captureMute;
        }

        public static void SetVolume(int dataFlow, int level) {
            IMMDeviceEnumerator enumerator = null;
            IMMDevice dev = null;
            object epvObj = null;
            try {
                enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorCom();
                enumerator.GetDefaultAudioEndpoint(dataFlow, 0, out dev);
                Guid iid = new Guid("5CDF2C82-841E-4546-9722-0CF74078229A");
                dev.Activate(ref iid, 23, IntPtr.Zero, out epvObj);
                IAudioEndpointVolume epv = (IAudioEndpointVolume)epvObj;
                Guid eventContext = Guid.Empty;
                epv.SetMasterVolumeLevelScalar((float)level / 100f, ref eventContext);
            } catch {}
            finally {
                if (epvObj != null) Marshal.ReleaseComObject(epvObj);
                if (dev != null) Marshal.ReleaseComObject(dev);
                if (enumerator != null) Marshal.ReleaseComObject(enumerator);
            }
        }

        public static void SetMute(int dataFlow, bool mute) {
            IMMDeviceEnumerator enumerator = null;
            IMMDevice dev = null;
            object epvObj = null;
            try {
                enumerator = (IMMDeviceEnumerator)new MMDeviceEnumeratorCom();
                enumerator.GetDefaultAudioEndpoint(dataFlow, 0, out dev);
                Guid iid = new Guid("5CDF2C82-841E-4546-9722-0CF74078229A");
                dev.Activate(ref iid, 23, IntPtr.Zero, out epvObj);
                IAudioEndpointVolume epv = (IAudioEndpointVolume)epvObj;
                Guid eventContext = Guid.Empty;
                epv.SetMute(mute, ref eventContext);
            } catch {}
            finally {
                if (epvObj != null) Marshal.ReleaseComObject(epvObj);
                if (dev != null) Marshal.ReleaseComObject(dev);
                if (enumerator != null) Marshal.ReleaseComObject(enumerator);
            }
        }
    }
"@
    Add-Type -TypeDefinition $code -ErrorAction SilentlyContinue
    $volState = [AudioCtrl]::GetAudioState()
    $out["volume"] = [int]($volState.Split(';')[0])
    $out["mute"] = [System.Convert]::ToBoolean($volState.Split(';')[1])
    $out["mic_volume"] = [int]($volState.Split(';')[2])
    $out["mic_mute"] = [System.Convert]::ToBoolean($volState.Split(';')[3])
} catch {
    $out["volume"] = 70
    $out["mute"] = $false
    $out["mic_volume"] = 50
    $out["mic_mute"] = $false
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
