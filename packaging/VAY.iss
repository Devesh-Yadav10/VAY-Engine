[Setup]
AppId=VAYEngine.Desktop
AppName=VAY Engine
AppVersion=1.0.1
AppPublisher=VAY Studios
DefaultDirName={localappdata}\Programs\VAY Engine
DefaultGroupName=VAY Engine
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=VAY-Engine-1.0.1-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\vay-engine.exe
DisableProgramGroupPage=yes

[Dirs]
Name: "{localappdata}\VAY Engine\Workspace"; Flags: uninsneveruninstall

[Files]
Source: "..\target\release\vay-engine.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\docs\Guide.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\VAY Engine"; Filename: "{app}\vay-engine.exe"; WorkingDir: "{localappdata}\VAY Engine\Workspace"
Name: "{group}\Workspace"; Filename: "{localappdata}\VAY Engine\Workspace"
Name: "{group}\User guide"; Filename: "{app}\Guide.md"

[Run]
Filename: "{app}\vay-engine.exe"; WorkingDir: "{localappdata}\VAY Engine\Workspace"; Description: "Launch VAY Engine"; Flags: nowait postinstall skipifsilent
