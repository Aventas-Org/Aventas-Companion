; Per-user installer: no administrator prompt. Built by CI:
;   iscc /DAppVersion=0.1.0 /DExe=path\to\AventasCompanion.exe installer\companion.iss
#ifndef AppVersion
  #error Pass /DAppVersion
#endif
#ifndef Exe
  #error Pass /DExe
#endif

[Setup]
AppId={{6E0C6E0B-5C0F-4B2B-9B57-7E1D2A0D9C41}
AppName=Aventas Companion
AppVersion={#AppVersion}
AppPublisher=Aventas
AppPublisherURL=https://aventasgaming.com
DefaultDirName={localappdata}\Programs\Aventas Companion
DisableProgramGroupPage=yes
DisableDirPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=..\dist
OutputBaseFilename=AventasCompanionSetup
SetupIconFile=..\crates\app\assets\icon.ico
UninstallDisplayIcon={app}\AventasCompanion.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; The app may be sitting in the tray.
CloseApplications=force
RestartApplications=no

[Tasks]
Name: desktopicon; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "{#Exe}"; DestDir: "{app}"; DestName: "AventasCompanion.exe"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Aventas Companion"; Filename: "{app}\AventasCompanion.exe"
Name: "{userdesktop}\Aventas Companion"; Filename: "{app}\AventasCompanion.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Classes\aventas"; ValueType: string; ValueData: "URL:Aventas Companion"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\aventas"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\aventas\shell\open\command"; ValueType: string; ValueData: """{app}\AventasCompanion.exe"" ""%1"""
; The app writes this when "Start with Windows" is on.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Aventas Companion"; Flags: dontcreatekey uninsdeletevalue

[Run]
Filename: "{app}\AventasCompanion.exe"; Description: "Open Aventas Companion"; Flags: nowait postinstall skipifsilent
; Silent installs are updates: put the app back where it was.
Filename: "{app}\AventasCompanion.exe"; Flags: nowait; Check: WizardSilent

[UninstallRun]
; A copy in the tray would keep its own file from being removed.
Filename: "{sys}\taskkill.exe"; Parameters: "/f /im AventasCompanion.exe"; Flags: runhidden; RunOnceId: "CloseApp"
; Remove the saved sign-in from Windows Credential Manager.
Filename: "{sys}\cmdkey.exe"; Parameters: "/delete:""session.Aventas Companion"""; Flags: runhidden; RunOnceId: "ForgetSession"

[UninstallDelete]
Type: filesandordirs; Name: "{userappdata}\Aventas Companion"
; Downloaded game art.
Type: filesandordirs; Name: "{localappdata}\Aventas Companion"

[Code]
// Asked to close, the app only goes to the tray, and Windows then waits half a
// minute before forcing it. Nothing is lost: it saves every change as it is made.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/f /im AventasCompanion.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Result := '';
end;
