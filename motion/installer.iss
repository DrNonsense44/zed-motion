#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

[Setup]
AppId={{6B3D8F2A-7C1E-4A6E-9D2B-4F8E3A1C5B70}
AppName=Zed Motion
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\ZedMotion
DefaultGroupName=Zed Motion
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=Zed-Motion-Setup-{#AppVersion}
SetupIconFile=..\crates\zed\resources\windows\motion.ico
UninstallDisplayIcon={app}\zed.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Files]
Source: "..\package\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[InstallDelete]
Type: files; Name: "{app}\pending.txt"
Type: files; Name: "{app}\current.txt"
Type: files; Name: "{app}\current.txt.previous"
Type: files; Name: "{app}\pause-updates"

[UninstallDelete]
Type: dirifempty; Name: "{app}\versions"
Type: files; Name: "{app}\current.txt"
Type: files; Name: "{app}\current.txt.previous"
Type: files; Name: "{app}\pending.txt"
Type: files; Name: "{app}\failed.txt"
Type: files; Name: "{app}\update.lock"
Type: files; Name: "{app}\pause-updates"

[Icons]
Name: "{autoprograms}\Zed Motion"; Filename: "{app}\zed.exe"; IconFilename: "{app}\zed.exe"
Name: "{autodesktop}\Zed Motion"; Filename: "{app}\zed.exe"; IconFilename: "{app}\zed.exe"
Name: "{autoprograms}\Uninstall Zed Motion"; Filename: "{uninstallexe}"

[Run]
Filename: "{app}\zed.exe"; Description: "Launch Zed Motion"; Flags: nowait postinstall skipifsilent
