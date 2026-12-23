; The Windows setup program: one installer carrying every PianoMachine program, as
; KaraokeMachine's tools/platform/windows/installer.iss carries every one of its products.
;
; Compiled by tools/platform/windows/installer.sh, which stages the payload with tools/dist/bin.sh
; and passes the five defines below:
;
;   ISCC.exe /DPayload=...\dist\bin\windows /DGenerated=...\dist\setup\windows\generated
;            /DVersion=0.3.0 /DOutDir=...\dist\setup\windows
;            /DOutBase=pianomachine-setup-0.3.0-windows-x86_64 tools\platform\windows\installer.iss
;
; **This file names every file it installs.** installer.sh reads [Files] back out and reconciles it
; against the payload, so a file that arrives in dist/bin/windows and is not named here fails the
; build rather than being silently left out of the setup.
;
; **The console twins are not installed.** `pianomachine-console.exe` and its siblings exist so a
; Windows folder gives somebody something to type; an installed program has a Start menu entry and a
; PATH entry instead. The portable copy still carries them.
;
; **Per user, because everything it configures beyond the files is per user.** The .pmpkg and
; .pmbuild associations are written by the programs themselves (`--register`) under
; HKCU\Software\Classes, the PATH entry is HKCU\Environment, and the song library's start at sign-in
; is a value under HKCU's `Run` key, which `pm-library --autostart` writes. So no UAC prompt at any point, and
; the programs land in %LOCALAPPDATA%\Programs, where winget puts per-user software.

#ifndef Payload
  #error Payload is not defined. Run tools/platform/windows/installer.sh; it stages the folder this needs.
#endif
#ifndef Version
  #error Version is not defined. installer.sh reads it from Cargo.toml.
#endif
#ifndef OutDir
  #error OutDir is not defined.
#endif
#ifndef OutBase
  #error OutBase is not defined.
#endif
#ifndef Generated
  #error Generated is not defined. installer.sh writes the installed build's README there.
#endif

#define AppName "PianoMachine"
#define AppPublisher "Rangel Reale"
#define AppUrl "https://github.com/rrgmc/pianomachine"

[Setup]
; **Never change AppId.** It is what makes a second run an upgrade of the first rather than a second
; copy, and what lets the uninstaller be found. The version moves; this does not.
AppId={{6F0C2B1E-5A47-4C3D-9E2B-7A1D4E8C9B30}
AppName={#AppName}
AppVersion={#Version}
AppVerName={#AppName} {#Version}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}
VersionInfoVersion={#Version}

; Per user: `lowest` makes {autopf} %LOCALAPPDATA%\Programs and {group} this user's Start menu.
PrivilegesRequired=lowest
DefaultDirName={autopf}\{#AppName}
; The Start menu folder is a label in a list, so it takes the icon spelling rather than AppName --
; see [Icons]. An upgrade keeps whatever folder the first install chose (`UsePreviousGroup`).
DefaultGroupName=Piano Machine
AllowNoIcons=yes

ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0

OutputDir={#OutDir}
OutputBaseFilename={#OutBase}
; Three levels up: this script is in tools/platform/windows/.
SetupIconFile={#SourcePath}\..\..\..\icon\pianomachine.ico
UninstallDisplayIcon={app}\pianomachine.exe

Compression=lzma2/max
SolidCompression=yes

; Inno broadcasts WM_SETTINGCHANGE after the PATH edit in [Code], and refreshes the shell's icons
; after the programs claim .pmpkg and .pmbuild.
ChangesEnvironment=yes
ChangesAssociations=yes

WizardStyle=modern
; Inno finds the programs in use through the Restart Manager and offers to close them.
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Types]
Name: "full"; Description: "Everything"
Name: "app"; Description: "Just PianoMachine"
Name: "custom"; Description: "Choose what to install"; Flags: iscustom

[Components]
Name: "app"; Description: "PianoMachine -- learn MIDI and KAR songs, alone or in a band"; Types: full app custom; Flags: checkablealone
Name: "builder"; Description: "PM Package Builder -- curate a folder of songs into packages"; Types: full
Name: "library"; Description: "PM Library -- holds the home's songs for every PianoMachine"; Types: full
Name: "tools"; Description: "pm-pack -- the command line over specs and packages"; Types: full

[Tasks]
; Ticked: pm-pack is useless if it cannot be typed, and the others are harmless on a PATH. Removal
; on uninstall is in [Code].
Name: "addpath"; Description: "Add the installation folder to my PATH"; GroupDescription: "Set up:"
; **The associations are tasks, ticked by default, and made by the programs themselves** (see [Run]):
; `--register` owns the values under HKCU\Software\Classes, so this file holds no second copy of them.
; Only the two types PianoMachine invents: MIDI and KAR files are left to the programs that already
; own them. See `File associations` in docs/decisions/distribution.md.
Name: "assocpkg"; Description: "Open .pmpkg song packages with PianoMachine"; GroupDescription: "Set up:"; Components: app
Name: "assocbuild"; Description: "Open .pmbuild curated folders with the Package Builder"; GroupDescription: "Set up:"; Components: builder
Name: "desktopicon"; Description: "Create a desktop shortcut for PianoMachine"; GroupDescription: "Set up:"; Components: app; Flags: unchecked
; **Unticked by default**, unlike KaraokeMachine's: the library is an advanced program, and a full
; install should not leave one running at every sign-in for somebody who only wanted the app. The
; setup asks the program, as it asks the app and the Builder for their associations:
; `pm-library --autostart on` writes the `Run` value, and the library's page shows and changes the
; same registration. See `On a desktop the library lives in the icon bar` in
; docs/decisions/library.md.
Name: "libraryautostart"; Description: "Start the song library when I sign in"; GroupDescription: "Set up:"; Components: library; Flags: unchecked

[Files]
; -- the programs, one per component; no console twins, see the header ----------------------------
Source: "{#Payload}\pianomachine.exe";       DestDir: "{app}"; Components: app;        Flags: ignoreversion
Source: "{#Payload}\pm-package-builder.exe"; DestDir: "{app}"; Components: builder;    Flags: ignoreversion
Source: "{#Payload}\pm-library.exe";         DestDir: "{app}"; Components: library;    Flags: ignoreversion
Source: "{#Payload}\pm-pack.exe";            DestDir: "{app}"; Components: tools;      Flags: ignoreversion

; -- the terms, which travel with every copy: unconditional -----------------------------------------
Source: "{#Payload}\LICENSE.txt";                 DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}\LICENSE-GeneralUser-GS.txt";  DestDir: "{app}"; Flags: ignoreversion

; -- the README written for an installed build, not the folder document in the payload --------------
Source: "{#Generated}\README.txt"; DestDir: "{app}"; Flags: ignoreversion

[Dirs]
; The packages folder, so the Start menu entry below points at something before the first start.
; Under {userappdata}: the owner's own files, which survive the uninstall.
Name: "{userappdata}\PianoMachine\packages"; Components: app; Flags: uninsneveruninstall

[Icons]
; Each windowed program's icon is the one build.rs puts in its executable. **The app's shortcuts say
; two words, and everything else one**: a Start menu that cannot fit twelve characters cuts a single
; word mid-word; `Under its icon the app is "Piano Machine"` in docs/decisions/foundations.md.
Name: "{group}\Piano Machine";           Filename: "{app}\pianomachine.exe";       Components: app
Name: "{group}\PianoMachine packages";   Filename: "{userappdata}\PianoMachine\packages"; Components: app
Name: "{group}\PM Package Builder";      Filename: "{app}\pm-package-builder.exe"; Components: builder
Name: "{group}\PM Library";              Filename: "{app}\pm-library.exe";         Components: library
Name: "{group}\Read me first";           Filename: "{app}\README.txt"
Name: "{group}\Uninstall {#AppName}";    Filename: "{uninstallexe}"
Name: "{autodesktop}\Piano Machine";     Filename: "{app}\pianomachine.exe";       Components: app; Tasks: desktopicon

[Run]
; The windowed executables register themselves, so a double-click reaches the one with no console.
; No `nowait`: a GUI-subsystem program has nowhere to print a failure but its exit code.
Filename: "{app}\pianomachine.exe"; Parameters: "--register"; Tasks: assocpkg; \
  StatusMsg: "Associating .pmpkg files..."; Flags: runhidden
Filename: "{app}\pm-package-builder.exe"; Parameters: "--register"; Tasks: assocbuild; \
  StatusMsg: "Associating .pmbuild files..."; Flags: runhidden

; Starting at sign-in, made by the program for the reason the associations above are:
; crates/machine/pm-library/src/autostart.rs owns the `Run` value and what it starts -- the windowed
; pm-library.exe with `--background`, so a sign-in puts the icon in the bar and no window. Taking it
; back out is in [Code], at uninstall.
Filename: "{app}\pm-library.exe"; Parameters: "--autostart on"; Tasks: libraryautostart; \
  StatusMsg: "Starting the song library when you sign in..."; Flags: runhidden

; The WebView2 bootstrapper, when [Code] decided one was needed and fetched it.
Filename: "{tmp}\MicrosoftEdgeWebview2Setup.exe"; Parameters: "/silent /install"; \
  Check: WebView2WasFetched; StatusMsg: "Installing the Microsoft WebView2 runtime..."; Flags: runhidden

; Ticked: whoever just installed the app most likely wants to open it.
Filename: "{app}\pianomachine.exe"; Description: "Start PianoMachine now"; \
  Components: app; Flags: nowait postinstall skipifsilent
; **No "Start the song library now" here**, as in KaraokeMachine's setup. The library is an advanced
; program, and the finish page is read by somebody who wants the app. The sign-in task above starts
; it at the next sign-in, and the Start menu has it. See `On a desktop the library lives in the icon
; bar` in docs/decisions/library.md.

[UninstallRun]
; A RunOnceId each: Inno runs each id at most once per uninstall.
Filename: "{app}\pianomachine.exe"; Parameters: "--unregister"; Tasks: assocpkg; \
  RunOnceId: "unregister_pmpkg"; Flags: runhidden
Filename: "{app}\pm-package-builder.exe"; Parameters: "--unregister"; Tasks: assocbuild; \
  RunOnceId: "unregister_pmbuild"; Flags: runhidden

[InstallDelete]
; The PM Spec Editor, which earlier versions installed, is retired: an upgrade takes it away.
Type: files; Name: "{app}\pm-spec-editor.exe"
Type: files; Name: "{group}\PM Spec Editor.lnk"
; The app's shortcuts under the one-word spelling: Inno creates the new names and leaves an old
; shortcut standing, so an upgrade would show the app twice.
Type: files; Name: "{group}\PianoMachine.lnk"
Type: files; Name: "{autodesktop}\PianoMachine.lnk"

[UninstallDelete]
; A webview profile written beside an executable, should a program ever write one again: both name a
; per-user folder today, so this matches nothing.
Type: filesandordirs; Name: "{app}\*.WebView2"

[Code]

const
  EnvironmentKey = 'Environment';

{ ---- WebView2 -------------------------------------------------------------------------------- }

#define WebView2Need "The Package Builder and PM Library need Microsoft''s WebView2 runtime, which is not on this computer."
#define WebView2Fallback "The Package Builder will open its pages in your normal web browser instead of in a window of its own, and PM Library will keep only its icon in the notification area."
#include "webview2.iss"

{ Only the programs that put a webview in a window care. The app draws with SDL and pm-pack has
  no window, so an install of those alone must not reach the network. }
function NeedsWebView2: Boolean;
begin
  Result := (WizardIsComponentSelected('builder') or WizardIsComponentSelected('library')) and
            not WebView2Installed;
end;

{ ---- the library's start at sign-in ------------------------------------------------------------ }

{ **Taken back out at uninstall whether or not the setup's task made it**, as KaraokeMachine's,
  because the library's page has the same switch, and a `Run` value left naming a program that is
  gone fails silently at every sign-in. The program does the removing: `--autostart off` is the one
  definition of what that takes.

  **Only when the value starts this install's copy**: `off` removes the value whatever it names, and
  this uninstaller must not take away a registration that belongs to another copy of the library.
  The value name is `RUN_VALUE` in crates/machine/pm-library/src/autostart.rs. }
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  LibraryRunValue = 'PianoMachine Library';

procedure StopStartingLibraryHere;
var
  Command, Exe: String;
  ResultCode: Integer;
begin
  Exe := ExpandConstant('{app}\pm-library.exe');
  if not FileExists(Exe) then
    exit;
  if not RegQueryStringValue(HKCU, RunKey, LibraryRunValue, Command) then
    exit;
  if Pos(Uppercase(Exe), Uppercase(Command)) = 0 then
    exit;
  Exec(Exe, '--autostart off', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;

{ ---- PATH ------------------------------------------------------------------------------------ }

{ Read with RegQueryStringValue and written back as an expandable string, so %USERPROFILE% and its
  friends in the user's Path stay unexpanded. }

function PathContains(const Haystack, Needle: String): Boolean;
begin
  Result := Pos(';' + Uppercase(Needle) + ';', ';' + Uppercase(Haystack) + ';') > 0;
end;

procedure AddToPath;
var
  Existing: String;
begin
  if not RegQueryStringValue(HKCU, EnvironmentKey, 'Path', Existing) then
    Existing := '';
  if PathContains(Existing, ExpandConstant('{app}')) then
    exit;
  if Existing = '' then
    Existing := ExpandConstant('{app}')
  else if Copy(Existing, Length(Existing), 1) = ';' then
    Existing := Existing + ExpandConstant('{app}')
  else
    Existing := Existing + ';' + ExpandConstant('{app}');
  RegWriteExpandStringValue(HKCU, EnvironmentKey, 'Path', Existing);
end;

{ Drops the entry this installer added, matched whole, and keeps every other. }
procedure RemoveFromPath;
var
  Existing, Rebuilt, Part, Target: String;
  P: Integer;
begin
  if not RegQueryStringValue(HKCU, EnvironmentKey, 'Path', Existing) then
    exit;
  Target := Uppercase(ExpandConstant('{app}'));
  Rebuilt := '';
  while Existing <> '' do
  begin
    P := Pos(';', Existing);
    if P = 0 then
    begin
      Part := Existing;
      Existing := '';
    end
    else
    begin
      Part := Copy(Existing, 1, P - 1);
      Existing := Copy(Existing, P + 1, Length(Existing));
    end;
    if (Part <> '') and (Uppercase(Part) <> Target) then
    begin
      if Rebuilt = '' then
        Rebuilt := Part
      else
        Rebuilt := Rebuilt + ';' + Part;
    end;
  end;
  RegWriteExpandStringValue(HKCU, EnvironmentKey, 'Path', Rebuilt);
end;

{ ---- wiring ---------------------------------------------------------------------------------- }

procedure InitializeWizard;
begin
  CreateWebView2Page;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (CurPageID = wpReady) and NeedsWebView2 then
    FetchWebView2;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addpath') then
    AddToPath;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
    RemoveFromPath;
    StopStartingLibraryHere;
  end;

  { Said once, at the end: what people fear of an uninstaller is that it takes their songs. }
  if (CurUninstallStep = usPostUninstall) and not UninstallSilent then
    MsgBox('{#AppName} has been removed.' + #13#10#13#10 +
           'Your packages, the downloaded instrument bank and the settings have been left alone. ' +
           'They are under:' + #13#10#13#10 +
           ExpandConstant('{userappdata}\PianoMachine') + #13#10 +
           ExpandConstant('{userappdata}\PianoMachine Library') + #13#10#13#10 +
           'Any .pmbuild file in a folder of songs has been left alone too. Delete these by hand ' +
           'if you want them gone.',
           mbInformation, MB_OK);
end;
