$ErrorActionPreference="Stop"
$base=Join-Path $env:LOCALAPPDATA "Programs\LanqiReader"
New-Item -ItemType Directory -Force -Path $base|Out-Null
foreach($name in "LanqiReader.exe","LICENSE","THIRD-PARTY-NOTICES.txt","README.md"){
 Copy-Item -LiteralPath (Join-Path $PSScriptRoot $name) -Destination $base
}
$menu=[Environment]::GetFolderPath("Programs")
$link=(New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $menu "Lanqi Reader.lnk"))
$link.TargetPath=Join-Path $base "LanqiReader.exe"
$link.WorkingDirectory=$base
$link.Save()
