#ifndef MyAppVersion
  #define MyAppVersion "0.1.7"
#endif
#ifndef MyAppOutputDir
  #define MyAppOutputDir "..\dist\v" + MyAppVersion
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
OutputDir={#MyAppOutputDir}
OutputBaseFilename=RustWinSettings-{#MyAppVersion}-x64-setup
SetupIconFile=..\assets\app.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
MinVersion=10.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
CloseApplications=yes
CloseApplicationsFilter=*.exe
ShowLanguageDialog=yes
LanguageDetectionMethod=uilanguage

[Languages]
Name: "chinesesimplified"; MessagesFile: "compiler:Default.isl,languages\ChineseSimplified.isl"
Name: "chinesetraditional"; MessagesFile: "compiler:Default.isl,languages\ChineseTraditional.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
chinesesimplified.TakeoverGroup=Windows 系统设置接管方式（卸载时自动完整还原）：
chinesesimplified.TakeoverNone=暂不接管系统默认设置（作为独立程序使用）
chinesesimplified.TakeoverHotkey=仅接管 Win + I 快捷键（开机自动守护快捷键）
chinesesimplified.TakeoverFull=全面接管系统设置入口（Win + I、ms-settings: 协议与桌面右键「显示设置 / 个性化」）
chinesesimplified.StartupGroup=开机默认预热与极速唤醒：
chinesesimplified.AutostartPrewarm=开机静默预热到系统托盘（推荐，约 5.5 MB 内存，开机首次 Win + I 即秒开）
chinesesimplified.RestoreShortcut=还原 Windows 默认设置
chinesesimplified.LaunchNow=立即启动 RustWinSettings

chinesetraditional.TakeoverGroup=Windows 系統設定接管方式（解除安裝時自動完整還原）：
chinesetraditional.TakeoverNone=暫不接管系統預設設定（作為獨立程式使用）
chinesetraditional.TakeoverHotkey=僅接管 Win + I 快速鍵（開機自動守護快速鍵）
chinesetraditional.TakeoverFull=全面接管系統設定入口（Win + I、ms-settings: 協定與桌面右鍵「顯示設定 / 個人化」）
chinesetraditional.StartupGroup=開機預設預熱與極速喚醒：
chinesetraditional.AutostartPrewarm=開機靜默預熱至系統匣（推薦，約 5.5 MB 記憶體，開機首次 Win + I 即秒開）
chinesetraditional.RestoreShortcut=還原 Windows 預設設定
chinesetraditional.LaunchNow=立即啟動 RustWinSettings

english.TakeoverGroup=Windows Settings Takeover Mode (fully restored on uninstall):
english.TakeoverNone=Do not replace Windows Settings (standalone app only)
english.TakeoverHotkey=Intercept Win + I hotkey only (auto-start hotkey daemon)
english.TakeoverFull=Full takeover (Win + I, ms-settings: protocol, Desktop Display & Personalize)
english.StartupGroup=Startup Pre-warming & Instant Wake:
english.AutostartPrewarm=Silently pre-warm in system tray at login (Recommended, ~5.5 MB RAM, instant Win + I)
english.RestoreShortcut=Restore Windows Default Settings
english.LaunchNow=Launch RustWinSettings now

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "autostart_prewarm"; Description: "{cm:AutostartPrewarm}"; GroupDescription: "{cm:StartupGroup}"
Name: "takeover_none"; Description: "{cm:TakeoverNone}"; GroupDescription: "{cm:TakeoverGroup}"; Flags: exclusive unchecked
Name: "takeover_hotkey"; Description: "{cm:TakeoverHotkey}"; GroupDescription: "{cm:TakeoverGroup}"; Flags: exclusive
Name: "takeover_full"; Description: "{cm:TakeoverFull}"; GroupDescription: "{cm:TakeoverGroup}"; Flags: exclusive unchecked

[Files]
Source: "..\target\release\RustWinSettings.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\rws-hotkey.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:RestoreShortcut}"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--restore-settings"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Parameters: "--init-install --lang={language} --takeover=none"; Flags: runhidden waituntilterminated; Tasks: takeover_none
Filename: "{app}\{#MyAppExeName}"; Parameters: "--init-install --lang={language} --takeover=hotkey"; Flags: runhidden waituntilterminated; Tasks: takeover_hotkey
Filename: "{app}\{#MyAppExeName}"; Parameters: "--init-install --lang={language} --takeover=full"; Flags: runhidden waituntilterminated; Tasks: takeover_full
Filename: "{app}\{#MyAppExeName}"; Parameters: "--init-install --prewarm=on"; Flags: runhidden waituntilterminated; Tasks: autostart_prewarm
Filename: "{app}\{#MyAppExeName}"; Parameters: "--init-install --prewarm=off"; Flags: runhidden waituntilterminated; Tasks: not autostart_prewarm
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchNow}"; Flags: nowait postinstall skipifsilent runascurrentuser

[UninstallRun]
Filename: "{app}\{#MyAppExeName}"; Parameters: "--restore-settings"; Flags: runhidden waituntilterminated; RunOnceId: "RestoreDefaultSettings"
