#ifndef AppVersion
  #define AppVersion "1.1.0"
#endif

#ifndef OutputBaseName
  #define OutputBaseName "rex-companion-windows-x86_64-setup"
#endif

[Setup]
AppId={{8E92D6F4-3B7A-4C91-9A2E-6F4B7C1D2E3F}
AppName=REx: Reincarnated Companion
AppVersion={#AppVersion}
AppPublisher=gregvreg
AppPublisherURL=https://github.com/gregvreg/rex-companion
AppSupportURL=https://github.com/gregvreg/rex-companion/issues
DefaultDirName={autopf}\REx Companion
DefaultGroupName=REx Companion
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\dist
OutputBaseFilename={#OutputBaseName}
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\icon.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\rex-companion.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\uninstall.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\icon.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\data\*.xlsx"; DestDir: "{app}\data"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\REx Reincarnated Companion"; Filename: "{app}\rex-companion.exe"; IconFilename: "{app}\icon.ico"
Name: "{autoprograms}\Uninstall REx Companion"; Filename: "{app}\uninstall.exe"; IconFilename: "{app}\icon.ico"
Name: "{autodesktop}\REx Reincarnated Companion"; Filename: "{app}\rex-companion.exe"; IconFilename: "{app}\icon.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\rex-companion.exe"; Description: "{cm:LaunchProgram,REx: Reincarnated Companion}"; Flags: nowait postinstall skipifsilent
