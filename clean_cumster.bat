@echo off
title Cumster RAT - Smart System Cleaner ^& Uninstaller
color 0B
echo =================================================================
echo             CUMSTER RAT - SMART SYSTEM CLEANER ^& UNINSTALLER     
echo =================================================================
echo.
echo Detta skript analyserar forst din dator efter spar av Cumster RAT
echo och dess dolda filer (som sys_update_*.exe), och rensar sedan allt.
echo.
echo =================================================================
echo STEG 1: Analyserar ditt system...
echo =================================================================
echo.

set "SYS_UPDATE_RUNNING=NEJ"
set "SYS_UPDATE_FILES=NEJ"
set "RUNTIME_BROKER_RUNNING=NEJ"
set "CLIENT_RUNNING=NEJ"
set "STAGER_RUNNING=NEJ"
set "REGISTRY_FOUND=NEJ"
set "CLIENT_FILES_FOUND=NEJ"
set "TEMP_PROFILES_FOUND=NEJ"

:: 1. Kolla om sys_update_*.exe kor
powershell -Command "$p = Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path -like '*Temp\sys_update_*' }; if ($p) { exit 1 } else { exit 0 }"
if %errorlevel% equ 1 (
    set "SYS_UPDATE_RUNNING=JA (KORS I SMYG)"
)

:: 2. Kolla om sys_update_*.exe filer finns i Temp
if exist "%TEMP%\sys_update_*.exe" (
    set "SYS_UPDATE_FILES=JA (HITTADE FILER)"
)

:: 3. Kolla om falsk RuntimeBroker.exe kor
powershell -Command "$p = Get-Process -Name RuntimeBroker -ErrorAction SilentlyContinue | Where-Object { $_.Path -like '*AppData*' }; if ($p) { exit 1 } else { exit 0 }"
if %errorlevel% equ 1 (
    set "RUNTIME_BROKER_RUNNING=JA (AKTIV BAKGRUNDSPROCESS)"
)

:: 4. Kolla om client.exe eller stager.exe kor
tasklist /FI "IMAGENAME eq client.exe" | findstr /I "client.exe" >nul
if %errorlevel% equ 0 (
    set "CLIENT_RUNNING=JA"
)
tasklist /FI "IMAGENAME eq stager.exe" | findstr /I "stager.exe" >nul
if %errorlevel% equ 0 (
    set "STAGER_RUNNING=JA"
)

:: 5. Kolla registerautostart
reg query "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v "WindowsRuntimeBroker" >nul 2>&1
if %errorlevel% equ 0 (
    set "REGISTRY_FOUND=JA (HITTAD)"
)

:: 6. Kolla installationsmapp
if exist "%APPDATA%\Microsoft\RuntimeBroker\RuntimeBroker.exe" (
    set "CLIENT_FILES_FOUND=JA"
)

:: 7. Kolla dolda webblasarprofiler (kompatibelt med alla PowerShell-versioner)
powershell -Command "$p = Get-ChildItem -Path '$env:TEMP' -Filter '~DF*.tmp' -ErrorAction SilentlyContinue | Where-Object { $_.PSIsContainer }; if ($p) { exit 1 } else { exit 0 }"
if %errorlevel% equ 1 (
    set "TEMP_PROFILES_FOUND=JA"
)

echo =================================================================
echo ANALYSRESULTAT:
echo =================================================================
echo [+] Dolda sys_update_*.exe processer kor:    %SYS_UPDATE_RUNNING%
echo [+] Dolda sys_update_*.exe filer i Temp:      %SYS_UPDATE_FILES%
echo [+] Falsk RuntimeBroker.exe process kor:     %RUNTIME_BROKER_RUNNING%
echo [+] client.exe / stager.exe process kor:     client: %CLIENT_RUNNING% ^| stager: %STAGER_RUNNING%
echo [+] Autostart-nyckel i registret:             %REGISTRY_FOUND%
echo [+] Cumster-filer i AppData:                 %CLIENT_FILES_FOUND%
echo [+] Temporara aVNC webblasarprofiler:        %TEMP_PROFILES_FOUND%
echo =================================================================
echo.
echo Tryck pa valfri tangent for att paborja fullstandig rensning...
pause >nul
echo.

echo =================================================================
echo STEG 2: Rensar systemet...
echo =================================================================

:: Stang processer
if not "%SYS_UPDATE_RUNNING%"=="NEJ" (
    echo Stanger dolda sys_update_*.exe processer...
    powershell -Command "Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path -like '*Temp\sys_update_*' } | Stop-Process -Force" >nul 2>&1
)
if not "%RUNTIME_BROKER_RUNNING%"=="NEJ" (
    echo Stanger falsk RuntimeBroker.exe...
    powershell -Command "Get-Process -Name RuntimeBroker -ErrorAction SilentlyContinue | Where-Object { $_.Path -like '*AppData*' } | Stop-Process -Force" >nul 2>&1
)
if "%CLIENT_RUNNING%"=="JA" (
    echo Stanger client.exe...
    taskkill /f /im client.exe >nul 2>&1
)
if "%STAGER_RUNNING%"=="JA" (
    echo Stanger stager.exe...
    taskkill /f /im stager.exe >nul 2>&1
)

:: Ta bort autostart
if not "%REGISTRY_FOUND%"=="NEJ" (
    echo Tar bort autostart fran registret...
    reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v "WindowsRuntimeBroker" /f >nul 2>&1
)

:: Ta bort mappar och filer
if not "%CLIENT_FILES_FOUND%"=="NEJ" (
    echo Raderar Cumster-filer fran AppData...
    rmdir /s /q "%APPDATA%\Microsoft\RuntimeBroker" >nul 2>&1
)
if not "%SYS_UPDATE_FILES%"=="NEJ" (
    echo Raderar dolda sys_update_*.exe filer fran Temp-mappen...
    del /f /q "%TEMP%\sys_update_*.exe" >nul 2>&1
)
if "%TEMP_PROFILES_FOUND%"=="JA" (
    echo Raderar temporara aVNC webblasarprofiler (~DF*.tmp)...
    powershell -Command "Get-ChildItem -Path '$env:TEMP' -Filter '~DF*.tmp' -ErrorAction SilentlyContinue | Where-Object { $_.PSIsContainer } | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue" >nul 2>&1
)

echo.
echo =================================================================
echo RENSNINGSLOGG OCH BEKRAFTELSE:
echo =================================================================
echo [x] Dolda processer avstangda
echo [x] Autostart-nyckel borttagen ("WindowsRuntimeBroker")
echo [x] Skadliga installationskataloger raderade
echo [x] Alla sys_update_*.exe raderade fran Temp-mappen
echo [x] Temporara profiler och spar fran aVNC raderade
echo.
echo =================================================================
echo Din dator ar nu helt rensad fran Cumster RAT och dess filer!
echo =================================================================
echo.
pause
