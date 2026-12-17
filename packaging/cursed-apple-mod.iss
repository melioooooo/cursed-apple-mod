; Cursed Apple's Mods - Inno Setup 6 installer script.
; Built by the CI (per-user install, no admin rights needed):
;   ISCC.exe /DAppVersion=0.3.0 ^
;            /DAppBinary=C:\...\cursed-apple-mod-windows-x86_64.exe ^
;            /DOutputDir=C:\... ^
;            /DIconFile=C:\...\packaging\cursed-apple-mod.ico ^
;            packaging\cursed-apple-mod.iss
; Player data (%APPDATA%\cursed-apple-mod, %LOCALAPPDATA%\cursed-apple-mod)
; and the mods in Deadlock are left alone by the uninstaller.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef AppBinary
  #define AppBinary "cursed-apple-mod-windows-x86_64.exe"
#endif
#ifndef OutputDir
  #define OutputDir "."
#endif
#ifndef IconFile
  #define IconFile "cursed-apple-mod.ico"
#endif

[Setup]
AppId={{8E3A1F6C-6D2B-4A0E-9C0B-2F6A4E1D7B93}
AppName=Cursed Apple's Mods
AppVersion={#AppVersion}
AppVerName=Cursed Apple's Mods {#AppVersion}
AppPublisher=Cursed Apple's Mods
AppPublisherURL=https://github.com/melioooooo/cursed-apple-mod
AppSupportURL=https://github.com/melioooooo/cursed-apple-mod/issues
AppUpdatesURL=https://github.com/melioooooo/cursed-apple-mod/releases/latest
DefaultDirName={autopf}\Cursed Apple's Mods
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutputDir}
OutputBaseFilename=cursed-apple-mod-setup-windows-x86_64
SetupIconFile={#IconFile}
UninstallDisplayIcon={app}\cursed-apple-mod.exe
UninstallDisplayName=Cursed Apple's Mods
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#AppBinary}"; DestDir: "{app}"; DestName: "cursed-apple-mod.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Cursed Apple's Mods"; Filename: "{app}\cursed-apple-mod.exe"
Name: "{autodesktop}\Cursed Apple's Mods"; Filename: "{app}\cursed-apple-mod.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Classes\cursed-apple-mod"; ValueType: string; ValueName: ""; ValueData: "URL:Cursed Apple's Mods"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\cursed-apple-mod"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\cursed-apple-mod\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\cursed-apple-mod.exe"" ""%1"""; Flags: uninsdeletekey

[Run]
Filename: "{app}\cursed-apple-mod.exe"; Description: "{cm:LaunchProgram,Cursed Apple's Mods}"; Flags: nowait postinstall skipifsilent
