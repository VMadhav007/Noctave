[Setup]
#ifdef SignedBuild
SignTool=noctave
SignedUninstaller=yes
#endif
AppId=Noctave
AppName=Noctave
AppVersion={#Version}
DefaultDirName={localappdata}\Programs\Noctave
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
OutputDir=..\target\dist
OutputBaseFilename=Noctave-Setup
SetupIconFile=..\assets\noctave.ico
UninstallDisplayIcon={app}\bin\noctave.exe
Compression=lzma2/fast
SolidCompression=yes

[Files]
Source: "{#Payload}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{userprograms}\Noctave"; Filename: "{app}\bin\noctave.exe"; WorkingDir: "{app}\bin"

[Run]
Filename: "{app}\bin\noctave.exe"; Description: "Launch Noctave"; Flags: nowait postinstall skipifsilent
