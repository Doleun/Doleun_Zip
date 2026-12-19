#define MyAppName "Doleun_Zip"
#define MyAppVersion "1.4.0"
#define MyAppPublisher "Doleun"
#define MyAppExeName "doleun_zip.exe"

[Setup]
AppId={{E358D7AA-98F4-4F82-B36E-FC8A355A8A89}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=Doleun_Zip-{#MyAppVersion}-setup
SetupIconFile=..\assets\icons\app-icon.ico
UninstallDisplayIcon={app}\icon.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes

[Languages]
Name: "korean"; MessagesFile: "compiler:Languages\Korean.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "zipassoc"; Description: ".zip 파일을 Doleun_Zip으로 연결"; GroupDescription: "파일 연결:"; Flags: checkedonce

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\icons\app-icon.ico"; DestDir: "{app}"; DestName: "icon.ico"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\icon.ico"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\icon.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#MyAppName}}"; Flags: nowait postinstall

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM {#MyAppExeName}"; Flags: runhidden; RunOnceId: "CloseRunningApp"
Filename: "{app}\{#MyAppExeName}"; Parameters: "--unregister"; Flags: runhidden; RunOnceId: "UnregisterAssociations"
Filename: "{sys}\ie4uinit.exe"; Parameters: "-show"; Flags: runhidden; RunOnceId: "RefreshShellIcons"

[UninstallDelete]
Type: filesandordirs; Name: "{userappdata}\Doleun_Zip"

[Code]
procedure CurStepChanged(CurStep: TSetupStep);
var
  SettingsDir: String;
  SettingsPath: String;
  ResultCode: Integer;
begin
  if CurStep = ssPostInstall then
  begin
    SettingsDir := ExpandConstant('{userappdata}\Doleun_Zip');
    SettingsPath := SettingsDir + '\settings.json';
    if not FileExists(SettingsPath) then
    begin
      if WizardIsTaskSelected('zipassoc') then
      begin
        Exec(ExpandConstant('{app}\{#MyAppExeName}'), '--register-zip', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
      end
      else
      begin
        ForceDirectories(SettingsDir);
        SaveStringToFile(SettingsPath, '{"schema_version":1,"zip_association":false}', False);
      end;
    end;
  end;
end;
