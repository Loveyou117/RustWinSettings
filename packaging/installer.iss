#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif

#define MyAppName "RustWinSettings"
#define MyAppPublisher "Loveyou117"
#define MyAppURL "https://github.com/Loveyou117/RustWinSettings"
#define MyAppExeName "RustWinSettings.exe"

[Setup]
AppId={{B8F7C6D2-4A1E-49C3-8F5D-7E2A9B1C0100}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} v{#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=RustWinSettings-{#MyAppVersion}-x64-setup
SetupIconFile=..\assets\app.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequiredOverridesAllowed=dialog
CloseApplications=yes
CloseApplicationsFilter=*.exe

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut (创建桌面快捷方式)"; GroupDescription: "Additional shortcuts:"
Name: "autostart_hotkey"; Description: "Auto-start Win+I interception daemon (开机自启 Win+I 接管守护)"; GroupDescription: "Windows 11 Integration:"; Flags: unchecked

[Files]
Source: "..\target\release\RustWinSettings.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\rws-hotkey.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Restore Windows Default Settings"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--restore-settings"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "RustWinSettingsHotkey"; ValueData: """{app}\rws-hotkey.exe"""; Flags: uninsdeletevalue; Tasks: autostart_hotkey

[Run]
Filename: "{app}\rws-hotkey.exe"; Flags: nowait skipifsilent; Tasks: autostart_hotkey
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName} now"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\{#MyAppExeName}"; Parameters: "--restore-settings"; Flags: runhidden; RunOnceId: "RestoreDefaultSettings"
