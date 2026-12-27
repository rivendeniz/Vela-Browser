#ifndef AppVersion
  #define AppVersion "2.1.0"
#endif
[Setup]
AppId=VELA.Browser
AppName=VELA Tarayıcı
AppVersion={#AppVersion}
AppPublisher=VELA
DefaultDirName={localappdata}\Programs\VELA
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
SetupIconFile=assets\vela.ico
UninstallDisplayIcon={app}\VELA.exe
OutputDir=dist
OutputBaseFilename=VELA_Kurulum
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
[Languages]
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"
[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"
[Files]
Source: "target\release\VELA.exe"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{autoprograms}\VELA Tarayıcı"; Filename: "{app}\VELA.exe"
Name: "{autodesktop}\VELA Tarayıcı"; Filename: "{app}\VELA.exe"; Tasks: desktopicon
[Run]
Filename: "{app}\VELA.exe"; Description: "{cm:LaunchProgram,VELA}"; Flags: nowait postinstall skipifsilent
