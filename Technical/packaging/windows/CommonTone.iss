; Common Tone for Windows, made with Inno Setup 7.
;
; Run Technical/packaging/build.py, not this file: it writes parts.iss from parts.json, with the
; parts, their files and their folders, and calls the compiler.
;
; Silent use:
;   CommonTone-Setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
;     /COMPONENTS="vst3,clap"        only these parts
;     /USERLIBRARY="D:\My library"   where the Max for Live devices go, if it is not found by itself
; Exit code 7: a program uses the plugins, nothing was changed. 20: the Max for Live devices could
; not be written, all else is installed.

#include Parts

[Setup]
AppId={#AppId}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppName}
#ifdef Url
AppPublisherURL={#Url}
AppUpdatesURL={#Url}/releases
#endif
VersionInfoVersion={#AppVersion}
VersionInfoDescription={#AppName} Setup
; Live looks for VST3 plugins in one folder only, and that one belongs to the administrator.
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupArchitecture=x64
MinVersion=10.0
DefaultDirName={autopf}\{#AppName}
DisableDirPage=auto
DisableProgramGroupPage=yes
DefaultGroupName={#AppName}
UninstallDisplayName={#AppName}
WizardStyle=modern
WizardSizePercent=120
Compression=lzma2/max
SolidCompression=yes
; Wide enough to notice that the VST3 and the CLAP file are the same.
LZMADictionarySize=131072
SetupLogging=yes
; Inno would close Live, with the Set in it, when it runs silently. PrepareToInstall below looks for
; itself and stops instead.
CloseApplications=no
RestartApplications=no
; Optional signing, see INSTALL.md. Without a certificate none of this is used.
#ifdef UninstallerDir
SignedUninstaller=yes
SignedUninstallerDir={#UninstallerDir}
#endif

[Types]
Name: "full"; Description: "Everything"
Name: "custom"; Description: "Choose parts"; Flags: iscustom

[Messages]
SelectDirLabel3=The programs go into the following folder. The plugins always go to the folder where Live and other programs look for them.
SelectComponentsLabel2=Tick what you want. Run this setup again at any time to add or take away parts.
ConfirmUninstall=Remove %1 from this computer?%n%nLive Sets that use it will show gaps until you install it again. Your own presets and settings stay.

[Code]
const
  Sub = '{#DevicesSubfolder}';
  RecordName = '{#DevicesRecord}';
  RecordHead = '{#DevicesHead}';
  MadeMark = '{#DevicesMade}';

var
  LibraryPage: TInputDirWizardPage;
  LibraryList: TNewListBox;
  // Two lists that belong together: folders, and how each was found.
  Libraries, LibraryReasons: TStringList;
  // Folders of everybody who is logged in.
  AppDatas, LocalAppDatas, DocumentFolders: TStringList;
  // Where the devices went last time. Read at the start, because Setup overwrites it half-way.
  LibraryBefore: String;
  Notes: String;
  DevicesFailed: Boolean;

// ------------------------------------------------------------------------------------ people

procedure AddPerson(const AppData, LocalAppData, Documents: String);
begin
  if AppDatas.IndexOf(AppData) < 0 then begin
    AppDatas.Add(AppData);
    LocalAppDatas.Add(LocalAppData);
    DocumentFolders.Add(Documents);
  end;
end;

function ShellFolder(const Person, Profile, Name, Usual: String): String;
begin
  if not RegQueryStringValue(HKEY_USERS, Person + '\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders', Name, Result) then
    Result := Usual;
  StringChangeEx(Result, '%USERPROFILE%', Profile, True);
end;

// Setup runs as administrator. If somebody else's password was needed for that, "my documents" are
// that person's. So look at everybody who is logged in.
procedure FindPeople;
var
  People: TArrayOfString;
  I: Integer;
  Profile: String;
begin
  AppDatas := TStringList.Create;
  LocalAppDatas := TStringList.Create;
  DocumentFolders := TStringList.Create;
  AddPerson(ExpandConstant('{userappdata}'), ExpandConstant('{localappdata}'), ExpandConstant('{userdocs}'));
  if RegGetSubkeyNames(HKEY_USERS, '', People) then
    for I := 0 to GetArrayLength(People) - 1 do
      if ((Pos('S-1-5-21-', People[I]) = 1) or (Pos('S-1-12-1-', People[I]) = 1)) and (Pos('_Classes', People[I]) = 0) then
        if RegQueryStringValue(HKLM64, 'SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList\' + People[I], 'ProfileImagePath', Profile) then begin
          StringChangeEx(Profile, '%SystemDrive%', ExpandConstant('{sd}'), True);
          AddPerson(ShellFolder(People[I], Profile, 'AppData', Profile + '\AppData\Roaming'),
            ShellFolder(People[I], Profile, 'Local AppData', Profile + '\AppData\Local'),
            ShellFolder(People[I], Profile, 'Personal', Profile + '\Documents'));
        end;
end;

// ------------------------------------------------------------------------------------ User Library

// 'Live 12.4.16' as text that sorts after 12.4.9. A beta comes before its release.
function LiveKey(const Name: String): String;
var
  I, Count: Integer;
  Digits: String;
  Beta: Boolean;
begin
  Result := '';
  if (Pos('Live ', Name) <> 1) or (Length(Name) < 6) or not ((Name[6] >= '0') and (Name[6] <= '9')) then
    Exit;
  Count := 0;
  Beta := False;
  I := 6;
  while I <= Length(Name) do begin
    Digits := '';
    while (I <= Length(Name)) and (Name[I] >= '0') and (Name[I] <= '9') do begin
      Digits := Digits + Name[I];
      I := I + 1;
    end;
    if Digits = '' then
      Break;
    Result := Result + Copy('0000000', 1, 7 - Length(Digits)) + Digits;
    Count := Count + 1;
    if Beta or (I > Length(Name)) then
      Break;
    if (Name[I] = 'b') or (Copy(Name, I, 2) = ' b') then begin
      Beta := True;
      while Count < 4 do begin
        Result := Result + '0000000';
        Count := Count + 1;
      end;
      if Name[I] = ' ' then
        I := I + 1;
    end else if Name[I] <> '.' then
      Break;
    I := I + 1;
  end;
  while Count < 4 do begin
    Result := Result + '0000000';
    Count := Count + 1;
  end;
  if not Beta then
    Result := Result + '9999999';
end;

// Live writes the place of the User Library into Library.cfg: ProjectPath joined with ProjectName.
function LibraryIn(const Cfg: String): String;
var
  Raw: AnsiString;
  Text, Place, Name: String;
  Doc, Node: Variant;
  I: Integer;
begin
  Result := '';
  if not FileExists(Cfg) or not LoadStringFromLockedFile(Cfg, Raw) then
    Exit;
  try
    Text := Utf8Decode(Raw);
    I := Pos('<Ableton', Text);
    if I = 0 then
      Exit;
    // Without its first line, which would tell the parser that this is not Unicode text.
    Delete(Text, 1, I - 1);
    Doc := CreateOleObject('Msxml2.DOMDocument.6.0');
    Doc.async := False;
    if not Doc.loadXML(Text) then
      Exit;
    Node := Doc.selectSingleNode('//UserLibrary/LibraryProject/ProjectPath/@Value');
    Place := Node.text;
    Node := Doc.selectSingleNode('//UserLibrary/LibraryProject/ProjectName/@Value');
    Name := Node.text;
  except
    Log('Cannot read ' + Cfg + ': ' + GetExceptionMessage);
    Exit;
  end;
  if (Place <> '') and (Name <> '') then begin
    StringChangeEx(Place, '/', '\', True);
    Result := RemoveBackslashUnlessRoot(AddBackslash(Place) + Name);
  end;
end;

procedure AddLibrary(const Folder, Reason: String);
begin
  Log('User Library: ' + Folder + ' (' + Reason + ')');
  if not DirExists(Folder) then
    Log('  is not reachable')
  else if Libraries.IndexOf(Folder) < 0 then begin
    Libraries.Add(Folder);
    LibraryReasons.Add(Reason);
  end;
end;

// Every User Library that can be reached, best first.
procedure FindLibraries;
var
  Person, I: Integer;
  Top, Folder, Key: String;
  Versions: TStringList;
  F: TFindRec;
begin
  Libraries := TStringList.Create;
  LibraryReasons := TStringList.Create;
  for Person := 0 to AppDatas.Count - 1 do begin
    Top := AppDatas[Person] + '\{#LiveSettings}';
    Versions := TStringList.Create;
    if FindFirst(Top + '\Live *', F) then
      try
        repeat
          Key := LiveKey(F.Name);
          if (F.Attributes and FILE_ATTRIBUTE_DIRECTORY <> 0) and (Key <> '') then
            Versions.Add(Key + '|' + F.Name);
        until not FindNext(F);
      finally
        FindClose(F);
      end;
    Versions.Sort;
    for I := Versions.Count - 1 downto 0 do begin
      Key := Copy(Versions[I], Pos('|', Versions[I]) + 1, 1000);
      Folder := LibraryIn(Top + '\' + Key + '\Preferences\Library.cfg');
      if Folder = '' then
        Folder := LibraryIn(Top + '\' + Key + '\Library.cfg');
      if Folder <> '' then
        AddLibrary(Folder, Key + ' uses it');
    end;
    Versions.Free;
  end;
  for Person := 0 to DocumentFolders.Count - 1 do
    if DirExists(DocumentFolders[Person] + '\{#LiveLibrary}') then
      AddLibrary(DocumentFolders[Person] + '\{#LiveLibrary}', 'the usual place');
end;

// ------------------------------------------------------------------------------------ devices
// The same rules as in devices.py, which explains them.

// Whether a line of the list names a file that we could have written. Anybody can edit that list,
// so it must not be able to point anywhere else.
function OurPlace(const Place: String): Boolean;
var
  I: Integer;
  Kinds: TArrayOfString;
  Rest: String;
begin
  Result := False;
  ListKinds(Kinds);
  for I := 0 to GetArrayLength(Kinds) - 1 do
    if Pos(Kinds[I] + '/' + Sub + '/', Place) = 1 then begin
      Rest := Copy(Place, Length(Kinds[I] + '/' + Sub + '/') + 1, 1000);
      Result := (Length(Rest) > 5) and (Copy(Rest, Length(Rest) - 4, 5) = '.amxd') and (Pos('/', Rest) = 0)
        and (Pos('\', Rest) = 0) and (Pos(':', Rest) = 0) and (Pos('*', Rest) = 0) and (Pos('?', Rest) = 0);
      Exit;
    end;
end;

// Whether we could have made this folder: one of Live's own, on the way to the devices.
function OurParent(const Place: String): Boolean;
var
  I: Integer;
  Kinds: TArrayOfString;
begin
  Result := False;
  ListKinds(Kinds);
  for I := 0 to GetArrayLength(Kinds) - 1 do
    if (Place <> '') and (Pos(Place + '/', Kinds[I] + '/') = 1) then
      Result := True;
end;

// Where setup put the device before it went into the library. Empty for a place that is not ours.
function Origin(const Place: String): String;
var
  I: Integer;
  Kinds, Names: TArrayOfString;
begin
  Result := '';
  ListKinds(Kinds);
  ListKindNames(Names);
  for I := 0 to GetArrayLength(Kinds) - 1 do
    if Pos(Kinds[I] + '/' + Sub + '/', Place) = 1 then
      Result := ExpandConstant('{#DevicesSource}\') + Names[I] + '\' + Copy(Place, Length(Kinds[I] + '/' + Sub + '/') + 1, 1000);
end;

function Native(const Library, Place: String): String;
begin
  Result := Place;
  StringChangeEx(Result, '/', '\', True);
  Result := AddBackslash(Library) + Result;
end;

procedure ReadRecord(const Library: String; Places, Sums, Made: TStringList);
var
  Lines: TArrayOfString;
  I: Integer;
  S: String;
begin
  if not FileExists(Native(Library, RecordName)) or not LoadStringsFromFile(Native(Library, RecordName), Lines) then
    Exit;
  for I := 0 to GetArrayLength(Lines) - 1 do begin
    S := Lines[I];
    if Pos(MadeMark, S) = 1 then begin
      Delete(S, 1, Length(MadeMark));
      if OurParent(S) then
        Made.Add(S);
    end else if (Copy(S, 65, 2) = '  ') and OurPlace(Copy(S, 67, 1000)) then begin
      Places.Add(Copy(S, 67, 1000));
      Sums.Add(LowerCase(Copy(S, 1, 64)));
    end;
  end;
end;

procedure WriteRecord(const Library: String; Places, Sums, Made: TStringList);
var
  Lines: TArrayOfString;
  I: Integer;
begin
  SetArrayLength(Lines, 1 + Made.Count + Places.Count);
  Lines[0] := RecordHead;
  for I := 0 to Made.Count - 1 do
    Lines[1 + I] := MadeMark + Made[I];
  for I := 0 to Places.Count - 1 do
    Lines[1 + Made.Count + I] := Sums[I] + '  ' + Places[I];
  if not SaveStringsToUTF8FileWithoutBOM(Native(Library, RecordName), Lines, False) then
    RaiseException('Cannot write ' + Native(Library, RecordName));
end;

procedure Note(const S: String);
begin
  Log(S);
  Notes := Notes + S + #13#10;
end;

// Deletes one device of ours unless the person changed it. False if it is ours but cannot be deleted.
function Forget(const Library, Place, Sum: String): Boolean;
var
  F, Now: String;
begin
  Result := True;
  F := Native(Library, Place);
  if not FileExists(F) then
    Exit;
  try
    Now := GetSHA256OfFile(F);
  except
    Now := Sum;
  end;
  if Now <> Sum then
    Note('You had changed ' + ExtractFileName(F) + ', so it stays: ' + F)
  else if not DeleteFile(F) then begin
    Note('Could not delete ' + F + '. Is it open in a program?');
    Result := False;
  end;
end;

procedure RemoveDevices(const Library: String);
var
  Places, Sums, Made: TStringList;
  Kinds: TArrayOfString;
  I, Deep: Integer;
begin
  Places := TStringList.Create;
  Sums := TStringList.Create;
  Made := TStringList.Create;
  ReadRecord(Library, Places, Sums, Made);
  Log('Removing ' + IntToStr(Places.Count) + ' devices from ' + Library);
  for I := Places.Count - 1 downto 0 do
    if Forget(Library, Places[I], Sums[I]) then begin
      Places.Delete(I);
      Sums.Delete(I);
    end;
  // RemoveDir refuses if there is anything in the folder.
  ListKinds(Kinds);
  for I := 0 to GetArrayLength(Kinds) - 1 do
    RemoveDir(Native(Library, Kinds[I] + '/' + Sub));
  for Deep := 1 to 5 do
    for I := 0 to Made.Count - 1 do
      RemoveDir(Native(Library, Made[I]));
  // What could not be deleted stays on the list, so that it is known as ours next time.
  if Places.Count = 0 then
    DeleteFile(Native(Library, RecordName))
  else
    try
      WriteRecord(Library, Places, Sums, Made);
    except
      Log(GetExceptionMessage);
    end;
end;

function SpareName(const F: String): String;
var
  N: Integer;
  Extra: String;
begin
  N := 1;
  Extra := '';
  repeat
    Result := ChangeFileExt(F, '') + ' (my version' + Extra + ')' + ExtractFileExt(F);
    N := N + 1;
    Extra := ' ' + IntToStr(N);
  until not FileExists(Result);
end;

// Puts one device into the library and into the lists.
procedure InstallDevice(const Library, Place, Source: String; Places, Sums, Made: TStringList);
var
  F, New, Now, Old, Kept, Step, Rest: String;
  I: Integer;
begin
  F := Native(Library, Place);
  New := GetSHA256OfFile(Source);
  I := Places.IndexOf(Place);
  Old := '';
  if I >= 0 then
    Old := Sums[I];
  if FileExists(F) then begin
    Now := GetSHA256OfFile(F);
    if (Now <> New) and (Now <> Old) then begin
      Kept := SpareName(F);
      if not RenameFile(F, Kept) then
        RaiseException('Cannot rename ' + F);
      Note('You had changed ' + ExtractFileName(F) + '. Your version is now called ' + ExtractFileName(Kept) + ', in the same folder.');
    end;
  end;
  // Which of Live's own folders were missing, so that removing can take them away again.
  Rest := Copy(Place, 1, Pos('/' + Sub + '/', Place));
  Step := '';
  while Pos('/', Rest) > 0 do begin
    Step := Step + Copy(Rest, 1, Pos('/', Rest) - 1);
    Delete(Rest, 1, Pos('/', Rest));
    if not DirExists(Native(Library, Step)) and (Made.IndexOf(Step) < 0) then
      Made.Add(Step);
    Step := Step + '/';
  end;
  if not ForceDirectories(ExtractFileDir(F)) or not CopyFile(Source, F + '.new', False) then
    RaiseException('Cannot write to ' + ExtractFileDir(F));
  DeleteFile(F);
  if not RenameFile(F + '.new', F) then begin
    DeleteFile(F + '.new');
    RaiseException('Cannot write ' + F + '. Is it open in a program?');
  end;
  if I >= 0 then
    Sums[I] := New
  else begin
    Places.Add(Place);
    Sums.Add(New);
  end;
end;

procedure InstallDevices(const Library: String);
var
  Places, Sums, Made, Now: TStringList;
  Kinds, Names, Devices: TArrayOfString;
  I, K: Integer;
begin
  Log('Max for Live devices go to ' + Library);
  Places := TStringList.Create;
  Sums := TStringList.Create;
  Made := TStringList.Create;
  Now := TStringList.Create;
  ReadRecord(Library, Places, Sums, Made);
  ListKinds(Kinds);
  ListKindNames(Names);
  // By name, because the folder may still hold devices of an older version, or somebody's own.
  ListDevices(Devices);
  try
    try
      for I := 0 to GetArrayLength(Devices) - 1 do
        for K := 0 to GetArrayLength(Names) - 1 do
          if Pos(Names[K] + '/', Devices[I]) = 1 then begin
            Now.Add(Kinds[K] + '/' + Sub + '/' + Copy(Devices[I], Length(Names[K]) + 2, 1000));
            InstallDevice(Library, Now[Now.Count - 1], Origin(Now[Now.Count - 1]), Places, Sums, Made);
          end;
      // Devices that this version no longer has.
      for I := Places.Count - 1 downto 0 do
        if Now.IndexOf(Places[I]) < 0 then begin
          if FileExists(Origin(Places[I])) then
            if GetSHA256OfFile(Origin(Places[I])) = Sums[I] then
              DeleteFile(Origin(Places[I]));
          if Forget(Library, Places[I], Sums[I]) then begin
            Places.Delete(I);
            Sums.Delete(I);
          end;
        end;
    finally
      WriteRecord(Library, Places, Sums, Made);
    end;
  except
    DevicesFailed := True;
    Note('The Max for Live devices could not be written to ' + Library + ': ' + GetExceptionMessage);
  end;
end;

// ------------------------------------------------------------------------------------ parts

// What Setup remembers of the last time.
function Before(const Name: String): String;
begin
  if not RegQueryStringValue(HKLM64, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\' + ExpandConstant('{#AppId}') + '_is1', Name, Result) then
    Result := '';
end;

// The parts that this setup installed last time.
function HadPart(const Part: String): Boolean;
begin
  Result := Pos(',' + Part + ',', ',' + Before('Inno Setup: Selected Components') + ',') > 0;
end;

// The programs get a folder of their own inside a folder that already holds something, so that
// nothing of the person's is replaced now or deleted later.
procedure OwnFolder;
var
  Dir: String;
  F: TFindRec;
  Full: Boolean;
begin
  Dir := RemoveBackslashUnlessRoot(WizardDirValue);
  if (CompareText(ExtractFileName(Dir), '{#AppName}') = 0) or (CompareText(Dir, RemoveBackslashUnlessRoot(Before('Inno Setup: App Path'))) = 0) then
    Exit;
  Full := False;
  if FindFirst(AddBackslash(Dir) + '*', F) then
    try
      repeat
        if (F.Name <> '.') and (F.Name <> '..') then
          Full := True;
      until Full or not FindNext(F);
    finally
      FindClose(F);
    end;
  if Full then
    WizardForm.DirEdit.Text := AddBackslash(Dir) + '{#AppName}';
end;

// Windows lets nobody write to a file while a program uses it.
function Held(const F: String): Boolean;
var
  S: TFileStream;
begin
  Result := False;
  if FileExists(F) then
    try
      S := TFileStream.Create(F, fmOpenReadWrite or fmShareExclusive);
      S.Free;
    except
      Log(F + ' is in use: ' + GetExceptionMessage);
      Result := True;
    end;
end;

// Says which file is in use and what to close, or nothing.
function InUse: String;
var
  Targets: TArrayOfString;
  I: Integer;
begin
  Result := '';
  ListTargets(Targets);
  for I := 0 to GetArrayLength(Targets) - 1 do
    if Held(ExpandConstant(Targets[I])) then begin
      if FindWindowByClassName('Ableton Live Window Class') <> 0 then
        Result := 'Ableton Live is open and uses Common Tone. Save your Set and close Live'
      else
        Result := 'A program that is open uses Common Tone, probably your music program. Close it';
      Result := Result + ' (file: ' + ExtractFileName(ExpandConstant(Targets[I])) + ').';
      Exit;
    end;
end;

// Copies in a person's own folder, made by install.py or by hand, would hide the new version.
procedure OldCopies;
var
  Copies: TArrayOfString;
  Person, I: Integer;
  F: String;
begin
  ListOldCopies(Copies);
  for Person := 0 to LocalAppDatas.Count - 1 do
    for I := 0 to GetArrayLength(Copies) - 1 do begin
      F := LocalAppDatas[Person] + Copies[I];
      if FileOrDirExists(F) then
        if SuppressibleMsgBox('There is an older copy of Common Tone here:' + #13#10 + F + #13#10#13#10
          + 'Music programs would use it instead of the new version. Delete the old copy?', mbConfirmation, MB_YESNO, IDNO) = IDYES then
          DelTree(F, True, True, True)
        else
          Note('An older copy stays, and may hide the new version: ' + F);
    end;
end;

// ------------------------------------------------------------------------------------ setup

function InitializeSetup: Boolean;
begin
  FindPeople;
  FindLibraries;
  Result := True;
end;

procedure LibraryClick(Sender: TObject);
begin
  if LibraryList.ItemIndex >= 0 then
    LibraryPage.Values[0] := Libraries[LibraryList.ItemIndex];
end;

procedure InitializeWizard;
var
  I: Integer;
  Hint: TNewStaticText;
begin
  LibraryPage := CreateInputDirPage(wpSelectComponents, 'Ableton User Library', 'Where do the Max for Live devices go?',
    'This should be the User Library that your copy of Live uses. In Live, Settings > Library shows where it is.', False, '');
  LibraryPage.Add('');
  LibraryBefore := GetPreviousData('UserLibrary', '');
  LibraryPage.Values[0] := ExpandConstant('{param:USERLIBRARY|}');
  if LibraryPage.Values[0] = '' then
    LibraryPage.Values[0] := LibraryBefore;
  if (LibraryPage.Values[0] = '') or not DirExists(LibraryPage.Values[0]) then
    if (Libraries.Count > 0) and (ExpandConstant('{param:USERLIBRARY|}') = '') then
      LibraryPage.Values[0] := Libraries[0];

  Hint := TNewStaticText.Create(LibraryPage);
  Hint.Parent := LibraryPage.Surface;
  Hint.Top := LibraryPage.Edits[0].Top + LibraryPage.Edits[0].Height + ScaleY(16);
  Hint.Width := LibraryPage.SurfaceWidth;
  Hint.Anchors := [akLeft, akTop, akRight];
  Hint.WordWrap := True;
  if Libraries.Count = 0 then begin
    Hint.Caption := 'None was found on this computer. If you use Live, start it once, look in Settings > Library and choose that folder here. '
      + 'If you do not use Live with Max, go back and take the tick away from the Max for Live devices.';
    if (LibraryPage.Values[0] = '') and not HadPart('m4l') then
      WizardSelectComponents('!m4l');
  end else begin
    Hint.Caption := 'Found on this computer:';
    LibraryList := TNewListBox.Create(LibraryPage);
    LibraryList.Parent := LibraryPage.Surface;
    LibraryList.Top := Hint.Top + Hint.Height + ScaleY(6);
    LibraryList.Width := LibraryPage.SurfaceWidth;
    LibraryList.Height := ScaleY(80);
    LibraryList.Anchors := [akLeft, akTop, akRight];
    for I := 0 to Libraries.Count - 1 do
      LibraryList.Items.Add(Libraries[I] + '   (' + LibraryReasons[I] + ')');
    LibraryList.ItemIndex := Libraries.IndexOf(LibraryPage.Values[0]);
    LibraryList.OnClick := @LibraryClick;
  end;
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := (PageID = LibraryPage.ID) and not WizardIsComponentSelected('m4l');
end;

function NextButtonClick(PageID: Integer): Boolean;
var
  F: String;
begin
  Result := True;
  if PageID = wpSelectDir then
    OwnFolder;
  if WizardSilent or (PageID <> LibraryPage.ID) then
    Exit;
  F := LibraryPage.Values[0];
  if not DirExists(F) then begin
    MsgBox('There is no such folder. Choose your User Library: Live shows it in Settings > Library.', mbError, MB_OK);
    Result := False;
  end else if (CompareText(ExtractFileName(F), 'User Library') <> 0) and not DirExists(F + '\Presets') then
    Result := MsgBox('This does not look like a User Library, which has a folder called Presets. Use it all the same?', mbConfirmation, MB_YESNO) = IDYES;
end;

function UpdateReadyMemo(Space, NewLine, MemoUserInfoInfo, MemoDirInfo, MemoTypeInfo, MemoComponentsInfo, MemoGroupInfo, MemoTasksInfo: String): String;
begin
  Result := MemoComponentsInfo + NewLine + NewLine + 'Plugins go to:' + NewLine + Space + ExpandConstant('{commoncf64}');
  if WizardIsComponentSelected('m4l') then
    Result := Result + NewLine + NewLine + 'Max for Live devices go to:' + NewLine + Space + LibraryPage.Values[0];
  Result := Result + NewLine + NewLine + MemoDirInfo;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := InUse;
  if Result <> '' then
    Result := Result + ' Then click Back, and Install again. Nothing has been changed so far.'
  else if WizardIsComponentSelected('m4l') and not DirExists(LibraryPage.Values[0]) then
    Result := 'There is no User Library at "' + LibraryPage.Values[0] + '". Nothing has been changed so far.';
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep <> ssPostInstall then
    Exit;
  if (LibraryBefore <> '') and (not WizardIsComponentSelected('m4l') or not PathSame(LibraryBefore, LibraryPage.Values[0])) then
    if DirExists(LibraryBefore) then
      RemoveDevices(LibraryBefore)
    else
      Note('The User Library of last time cannot be reached, so the Max for Live devices stay there: ' + LibraryBefore);
  if WizardIsComponentSelected('m4l') then
    InstallDevices(LibraryPage.Values[0]);
  OldCopies;
end;

procedure RegisterPreviousData(PreviousDataKey: Integer);
begin
  if WizardIsComponentSelected('m4l') then
    SetPreviousData(PreviousDataKey, 'UserLibrary', LibraryPage.Values[0]);
end;

function GetCustomSetupExitCode: Integer;
begin
  Result := 0;
  if DevicesFailed then
    Result := 20;
end;

procedure CurPageChanged(PageID: Integer);
begin
  if PageID <> wpFinished then
    Exit;
  with WizardForm do begin
    FinishedLabel.Caption := 'Common Tone is installed. Now show it to Live:' + #13#10#13#10
      + '1. Start Live and open Settings > Plug-Ins.' + #13#10
      + '2. Switch on "Use VST3 Plug-In System Folders".' + #13#10
      + '3. Click Rescan. The plugins are in the browser under Plug-Ins, Common Tone.';
    // Setup made room for its own, shorter text.
    FinishedLabel.AdjustHeight;
    RunList.Top := FinishedLabel.Top + FinishedLabel.Height + ScaleY(12);
    RunList.Height := FinishedPage.ClientHeight - RunList.Top - ScaleY(8);
  end;
  if (Notes <> '') and not WizardSilent then
    MsgBox(Notes, mbInformation, MB_OK);
end;

// ------------------------------------------------------------------------------------ uninstall

function InitializeUninstall: Boolean;
var
  S: String;
begin
  Result := False;
  S := InUse;
  while S <> '' do begin
    Log(S);
    if UninstallSilent or (MsgBox(S + #13#10#13#10 + 'Nothing has been removed so far.', mbError, MB_RETRYCANCEL) <> IDRETRY) then
      Exit;
    S := InUse;
  end;
  Result := True;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Library, Reason: String;
  I: Integer;
begin
  if CurUninstallStep = usUninstall then begin
    Library := GetPreviousData('UserLibrary', '');
    if FileExists(Native(Library, RecordName)) and (Library <> '') then
      RemoveDevices(Library)
    else if (Library <> '') and not DirExists(Library) then
      Reason := 'The User Library cannot be reached, so the Max for Live devices stay there: ' + Library;
    // The person may have moved the library since, or an earlier one was not connected during an
    // update. Our list tells where devices of ours are.
    FindPeople;
    FindLibraries;
    for I := 0 to Libraries.Count - 1 do
      if FileExists(Native(Libraries[I], RecordName)) then begin
        RemoveDevices(Libraries[I]);
        Reason := '';
      end;
    if Reason <> '' then
      Note(Reason);
  end;
  if (CurUninstallStep = usPostUninstall) and (Notes <> '') then
    SuppressibleMsgBox(Notes, mbInformation, MB_OK, IDOK);
end;
