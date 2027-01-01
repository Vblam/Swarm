; Swarm Browser (CEF) — Windows Installer (Inno Setup 6)
; Default install location: C:\Program Files\Swarm

#define MyAppName "Swarm"
#ifndef MyAppVersion
#define MyAppVersion "1.0.0"
#endif
#define MyAppPublisher "Swarm Browser"
#define MyAppExeName "swarm-browser.exe"

[Setup]
AppId={{7A4E9C21-5B3F-4D8E-9A12-8C6F2E1D4B90}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableDirPage=no
DisableProgramGroupPage=yes
AllowNoIcons=yes
OutputDir=..\dist
OutputBaseFilename=Swarm-Setup-{#MyAppVersion}
SetupIconFile=..\assets\swarm.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
Compression=zip/1
SolidCompression=no
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
CloseApplications=yes
RestartApplications=no
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[InstallDelete]
Type: files; Name: "{app}\swarm.exe"

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\libcef.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\icudtl.dat"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\*.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\*.pak"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\*.bin"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\target\release\*.dat"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\target\release\*.json"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\target\release\locales\*"; DestDir: "{app}\locales"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\assets\swarm.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\swarm.ico"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\swarm.ico"; Tasks: desktopicon

[Registry]
; Official Windows Default Web Browser Registration (StartMenuInternet + RegisteredApplications + ProgID)
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm"; ValueType: string; ValueName: ""; ValueData: "Swarm"; Flags: uninsdeletekey
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "Swarm"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Swarm — Fast, GPU-first, ad-blocking web browser"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities"; ValueType: string; ValueName: "ApplicationIcon"; ValueData: "{app}\{#MyAppExeName},0"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities\Startmenu"; ValueType: string; ValueName: "StartMenuInternet"; ValueData: "Swarm"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities\URLAssociations"; ValueType: string; ValueName: "http"; ValueData: "SwarmHTML"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities\URLAssociations"; ValueType: string; ValueName: "https"; ValueData: "SwarmHTML"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities\FileAssociations"; ValueType: string; ValueName: ".htm"; ValueData: "SwarmHTML"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities\FileAssociations"; ValueType: string; ValueName: ".html"; ValueData: "SwarmHTML"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities\FileAssociations"; ValueType: string; ValueName: ".shtml"; ValueData: "SwarmHTML"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities\FileAssociations"; ValueType: string; ValueName: ".xht"; ValueData: "SwarmHTML"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities\FileAssociations"; ValueType: string; ValueName: ".xhtml"; ValueData: "SwarmHTML"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities\FileAssociations"; ValueType: string; ValueName: ".webp"; ValueData: "SwarmHTML"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\Capabilities\FileAssociations"; ValueType: string; ValueName: ".svg"; ValueData: "SwarmHTML"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#MyAppExeName},0"
Root: HKLM; Subkey: "Software\Clients\StartMenuInternet\Swarm\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"""
Root: HKLM; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "Swarm"; ValueData: "Software\Clients\StartMenuInternet\Swarm\Capabilities"; Flags: uninsdeletevalue
Root: HKLM; Subkey: "Software\Classes\SwarmHTML"; ValueType: string; ValueName: ""; ValueData: "Swarm HTML Document"; Flags: uninsdeletekey
Root: HKLM; Subkey: "Software\Classes\SwarmHTML"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKLM; Subkey: "Software\Classes\SwarmHTML\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#MyAppExeName},0"
Root: HKLM; Subkey: "Software\Classes\SwarmHTML\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" --swarm-url=""%1"""

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent runasoriginaluser
Filename: "{app}\{#MyAppExeName}"; Flags: nowait runasoriginaluser; Check: WizardSilent

[Code]
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ResultCode: Integer;
begin
  Result := '';
  Exec('taskkill.exe', '/F /IM swarm-browser.exe /T', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec('taskkill.exe', '/F /IM swarm.exe /T', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;
