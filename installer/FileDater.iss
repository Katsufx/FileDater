; FileDater — installateur Windows (Inno Setup 6)
; Compiler avec : installer\build-installer.ps1
; Installation par utilisateur, sans droits administrateur.

#define AppName "FileDater"
; build-installer.ps1 passe la version lue dans Cargo.toml.
#ifndef AppVersion
#define AppVersion "0.2.1"
#endif
; Version numérique à quatre composantes, passée par build-installer.ps1 ;
; en compilation directe avec ISCC, passer aussi /DAppFileVersion=1.2.3.0.
#ifndef AppFileVersion
#define AppFileVersion "0.2.1.0"
#endif
#define AppPublisher "Katsu"
#define AppExeName "filedater.exe"
#define ProjectRoot ".."

[Setup]
; Identifiant stable : conserve le même emplacement lors des mises à jour.
AppId={{32A36615-AF1D-4ACA-92FC-315CF0C98912}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppCopyright=Copyright (C) 2026 Katsu
VersionInfoVersion={#AppFileVersion}
VersionInfoCompany={#AppPublisher}
VersionInfoDescription={#AppName}
SetupIconFile={#ProjectRoot}\assets\filedater.ico
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#ProjectRoot}\dist\installer
OutputBaseFilename={#AppName}-{#AppVersion}-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName={#AppName} {#AppVersion}
UninstallDisplayIcon={app}\{#AppExeName}
LicenseFile={#ProjectRoot}\LICENSE

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[CustomMessages]
french.DesktopIcon=Créer un raccourci sur le Bureau
english.DesktopIcon=Create a desktop shortcut
spanish.DesktopIcon=Crear un acceso directo en el escritorio
french.ShortcutsGroup=Raccourcis :
english.ShortcutsGroup=Shortcuts:
spanish.ShortcutsGroup=Accesos directos:
french.Uninstall=Désinstaller {#AppName}
english.Uninstall=Uninstall {#AppName}
spanish.Uninstall=Desinstalar {#AppName}
french.Launch=Lancer {#AppName}
english.Launch=Launch {#AppName}
spanish.Launch=Iniciar {#AppName}

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopIcon}"; GroupDescription: "{cm:ShortcutsGroup}"; Flags: unchecked

[Files]
Source: "{#ProjectRoot}\dist\{#AppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#ProjectRoot}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#ProjectRoot}\INSTALL.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#ProjectRoot}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#ProjectRoot}\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#ProjectRoot}\installer\LIRE-MOI.txt"; DestDir: "{app}\ffmpeg"; Flags: ignoreversion

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExeName}"
Name: "{group}\{cm:Uninstall}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:Launch}"; Flags: nowait postinstall skipifsilent
