$scriptDir = $PSScriptRoot

# Kontrollera om Dioxus CLI (dx) är installerat, annars fall tillbaka på standard 'cargo run'
$desktopCmd = "dx serve --package desktop"
if (-not (Get-Command dx -ErrorAction SilentlyContinue)) {
    $cargoDxPath = Join-Path $env:USERPROFILE ".cargo\bin\dx.exe"
    if (Test-Path $cargoDxPath) {
        $desktopCmd = "& `"$cargoDxPath`" serve --package desktop"
    } else {
        Write-Host "Dioxus CLI (dx) hittades inte. Faller tillbaka på 'cargo run --package desktop'..." -ForegroundColor Yellow
        $desktopCmd = "cargo run --package desktop"
    }
}

if (Get-Command wt.exe -ErrorAction SilentlyContinue) {
    $wtArgs = "-w new -d `"$scriptDir`" --title `"API`" --tabColor `"#4f46e5`" powershell -NoExit -Command `"cargo run --bin api`" `; " +
              "new-tab -d `"$scriptDir`" --title `"Desktop`" --tabColor `"#06b6d4`" powershell -NoExit -Command `"$desktopCmd`" `; " +
              "new-tab -d `"$scriptDir`" --title `"Client`" --tabColor `"#f59e0b`" powershell -NoExit -Command `"cargo run --bin client`""
    Start-Process wt.exe -ArgumentList $wtArgs
} else {
    Write-Host "Windows Terminal (wt.exe) hittades inte. Startar i separata PowerShell-fönster..." -ForegroundColor Yellow
    Start-Process powershell.exe -WorkingDirectory $scriptDir -ArgumentList "-NoExit -Command `"`$Host.UI.RawUI.WindowTitle = 'API'; cargo run --bin api`""
    Start-Process powershell.exe -WorkingDirectory $scriptDir -ArgumentList "-NoExit -Command `"`$Host.UI.RawUI.WindowTitle = 'Desktop'; $desktopCmd`""
    Start-Process powershell.exe -WorkingDirectory $scriptDir -ArgumentList "-NoExit -Command `"`$Host.UI.RawUI.WindowTitle = 'Client'; cargo run --bin client`""
}