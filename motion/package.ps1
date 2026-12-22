$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
New-Item -ItemType Directory package,package/bin,package/x64,package/arm64,dist | Out-Null
Copy-Item motion/README.md,motion/Rollback.ps1,LICENSE-APACHE,LICENSE-GPL,target/release/zed.exe package/
Get-ChildItem target/release -Filter '*.dll' | Copy-Item -Destination package/
Copy-Item target/release/cli.exe package/bin/zed.exe
Invoke-WebRequest https://github.com/microsoft/terminal/releases/download/v1.25.3131.0/Microsoft.Windows.Console.ConPTY.1.25.261109001.nupkg -OutFile conpty.zip
if ((Get-FileHash conpty.zip).Hash -ne '2d4f846e9b59ab85977d4d15022c696b36e5400f6320608be1c75d3d0195fee7') { throw 'ConPTY checksum mismatch' }
Expand-Archive conpty.zip conpty
Copy-Item conpty/runtimes/win-x64/native/conpty.dll package/
foreach ($arch in 'x64','arm64') {
    Copy-Item "conpty/build/native/runtimes/$arch/OpenConsole.exe" "package/$arch/"
}
Get-ChildItem conpty -File -Filter '*LICENSE*' | Copy-Item -Destination package/
Set-Content package/version.txt $env:MOTION_BUILD -Encoding ascii
Compress-Archive -Path package/* -DestinationPath dist/Motion.zip
$iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (!(Test-Path $iscc)) { choco install innosetup -y --no-progress }
if (!(Test-Path $iscc)) { $iscc = "$env:ProgramFiles\Inno Setup 6\ISCC.exe" }
& $iscc "/DAppVersion=$env:MOTION_VERSION" motion/installer.iss
$setup = Get-Item "dist/Zed-Motion-Setup-$env:MOTION_VERSION.exe"
$dir = Join-Path $env:RUNNER_TEMP "Motion smoke test"
$process = Start-Process $setup.FullName -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR=`"$dir`"" -Wait -PassThru
if ($process.ExitCode) { throw "Installer failed: $($process.ExitCode)" }
foreach ($name in 'zed.exe','bin/zed.exe','conpty.dll','x64/OpenConsole.exe','version.txt') {
    if ((Get-FileHash "$dir/$name").Hash -ne (Get-FileHash "package/$name").Hash) { throw "Incorrect installation: $name" }
}
$editor = Start-Process "$dir/zed.exe" -ArgumentList '--help' -Wait -PassThru
if ($editor.ExitCode) { throw "Installed editor failed: $($editor.ExitCode)" }
