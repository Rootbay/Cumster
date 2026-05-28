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
    [ComImport, Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    public interface IAudioEndpointVolume {
        [PreserveSig] int RegisterControlChangeNotify(IntPtr pNotify); 
        [PreserveSig] int UnregisterControlChangeNotify(IntPtr pNotify);
        [PreserveSig] int GetChannelCount(out uint pnChannelCount);
        [PreserveSig] int SetMasterVolumeLevel(float fLevelDB, ref Guid pguidEventContext);
        [PreserveSig] int SetMasterVolumeLevelScalar(float fLevel, ref Guid pguidEventContext);
        [PreserveSig] int GetMasterVolumeLevel(out float pfLevelDB);
        [PreserveSig] int GetMasterVolumeLevelScalar(out float pfLevel);
        [PreserveSig] int SetChannelVolumeLevel(uint nChannel, float fLevelDB, ref Guid pguidEventContext);
        [PreserveSig] int SetChannelVolumeLevelScalar(uint nChannel, float fLevel, ref Guid pguidEventContext);
        [PreserveSig] int GetChannelVolumeLevel(uint nChannel, out float pfLevelDB);
        [PreserveSig] int GetChannelVolumeLevelScalar(uint nChannel, out float pfLevel);
        [PreserveSig] int SetMute([MarshalAs(UnmanagedType.Bool)] bool bMute, ref Guid pguidEventContext);
        [PreserveSig] int GetMute([MarshalAs(UnmanagedType.Bool)] out bool pbMute);
    }
    [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    public interface IMMDevice {
        [PreserveSig] int Activate(ref Guid iid, int dwClsCtx, IntPtr pActivationParams, [MarshalAs(UnmanagedType.Interface)] out object ppInterface);
    }
    [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    public interface IMMDeviceEnumerator {
        [PreserveSig] int EnumAudioEndpoints(int dataFlow, int dwStateMask, [MarshalAs(UnmanagedType.Interface)] out object ppDevices);
        [PreserveSig] int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice ppDevice);
    }
    [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] public class MMDeviceEnumeratorCom { }
    public class AudioCtrl {
        public static string GetAudioState() {
            int renderVol = -1;
            bool renderMute = false;
            int captureVol = -1;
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
                    // Use role 0 (eConsole) to be consistent with setting volume in trolling.rs
                    enumerator.GetDefaultAudioEndpoint(0, 0, out renderDev);
                    renderDev.Activate(ref iid, 23, IntPtr.Zero, out renderEpv);
                    IAudioEndpointVolume epv = (IAudioEndpointVolume)renderEpv;
                    float vol = 0f;
                    epv.GetMasterVolumeLevelScalar(out vol);
                    renderVol = (int)Math.Round(vol * 100);
                    epv.GetMute(out renderMute);
                } catch {}
                try {
                    // Use role 0 (eConsole) for capturing
                    enumerator.GetDefaultAudioEndpoint(1, 0, out captureDev);
                    captureDev.Activate(ref iid, 23, IntPtr.Zero, out captureEpv);
                    IAudioEndpointVolume epv = (IAudioEndpointVolume)captureEpv;
                    float vol = 0f;
                    epv.GetMasterVolumeLevelScalar(out vol);
                    captureVol = (int)Math.Round(vol * 100);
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
    $rVol = [int]($volState.Split(';')[0])
    if ($rVol -ge 0) {
        $out["volume"] = $rVol
        $out["mute"] = [System.Convert]::ToBoolean($volState.Split(';')[1])
    }
    $cVol = [int]($volState.Split(';')[2])
    if ($cVol -ge 0) {
        $out["mic_volume"] = $cVol
        $out["mic_mute"] = [System.Convert]::ToBoolean($volState.Split(';')[3])
    }
} catch {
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
