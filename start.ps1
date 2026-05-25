$scriptDir = $PSScriptRoot
$wtArgs = "-w new -d `"$scriptDir`" --title `"API`" powershell -NoExit -Command `"cargo run --bin api`" `; " +
          "new-tab -d `"$scriptDir`" --title `"Desktop`" powershell -NoExit -Command `"dx serve --package desktop`" `; " +
          "new-tab -d `"$scriptDir`" --title `"Client`" powershell -NoExit -Command `"cargo run --bin client`""
Start-Process wt.exe -ArgumentList $wtArgs