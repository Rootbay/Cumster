$wshell = New-Object -ComObject wscript.shell
$wshell.AppActivate("HTML Forms")
Start-Sleep -Milliseconds 500
$wshell.SendKeys("{TAB}")
Start-Sleep -Milliseconds 200
$wshell.SendKeys("John")
