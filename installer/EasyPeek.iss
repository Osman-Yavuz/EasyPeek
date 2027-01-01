; EasyPeek kurulum programı. Derleme:
;   ISCC /DExe=target\release\EasyPeek.exe /DVersion=0.1.2 installer\EasyPeek.iss
; Yönetici yetkisi istemez, sürücü veya hizmet kurmaz, ağa bağlanmaz.
#ifndef Exe
  #error /DExe=<EasyPeek.exe yolu> gerekli
#endif
#ifndef Version
  #error /DVersion=<sürüm> gerekli
#endif
; src/consent.rs içindeki EULA_VERSION ve MECHANISM ile aynı olmalı. Farklı olursa
; program kurulumun yazdığı onayı tanımaz; tests/onay.rs bunu yakalar.
#define EulaVersion "1.1"
#define Mechanism "1"

[Setup]
AppId={{A6B0B1F2-6B0C-4C5B-9B52-6D1B1E7E5A41}
AppName=EasyPeek
AppVersion={#Version}
AppVerName=EasyPeek {#Version}
AppPublisherURL=https://github.com/Osman-Yavuz/EasyPeek
AppSupportURL=https://github.com/Osman-Yavuz/EasyPeek/issues
VersionInfoVersion={#Version}
VersionInfoDescription=EasyPeek kurulumu
SourceDir=..
OutputDir=target\kurulum
OutputBaseFilename=EasyPeek-Kurulum-x64
SetupIconFile=assets\icon.ico
UninstallDisplayIcon={app}\EasyPeek.exe
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
DefaultDirName={localappdata}\Programs\EasyPeek
DisableWelcomePage=yes
DisableDirPage=yes
DisableProgramGroupPage=yes
AppMutex=EasyPeekTekKopya
WizardStyle=modern
WizardSizePercent=130,140
ShowLanguageDialog=yes
; Seçenekler eski kurulumdaki seçimi değil, bilgisayarın şu anki durumunu gösterir.
UsePreviousTasks=no
SolidCompression=yes

[Languages]
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
tr.PageTitle=Sözleşme ve risk bildirimi
en.PageTitle=Agreement and risk notice
tr.PageText=EasyPeek kullanmak oyun hesabının kapatılmasına yol açabilir. Kabul etmezsen hiçbir şey kurulmaz.
en.PageText=Using EasyPeek may lead to your game account being closed. If you do not accept, nothing is installed.
tr.Read=Son Kullanıcı Lisans Sözleşmesini okudum ve kabul ediyorum.
en.Read=I have read and accept the End User License Agreement.
tr.Risk=Anti-cheat, oyun hesabı, ban ve diğer teknik riskleri anladım ve kabul ediyorum.
en.Risk=I understand and accept the anti-cheat, game account, ban and other technical risks.
tr.Accept=Kabul ediyorum ve kuruluma devam et
en.Accept=I accept, continue the installation
tr.Reject=Kabul etmiyorum ve kurulumu iptal et
en.Reject=I do not accept, cancel the installation
tr.Rejected=Sözleşmeyi kabul etmedin, kurulum iptal edildi. Bilgisayarına hiçbir şey kurulmadı.
en.Rejected=You did not accept the agreement, so the installation was cancelled. Nothing was installed on your computer.
tr.RejectedUpdate=Yeni sözleşmeyi kabul etmedin, güncelleme iptal edildi. Kurulu EasyPeek ve ayarların olduğu gibi duruyor.
en.RejectedUpdate=You did not accept the new agreement, so the update was cancelled. Your installed EasyPeek and settings are unchanged.
tr.Silent=EasyPeek sessiz kurulamaz: sözleşmeyi ekranda okuyup kabul etmen gerekir. Hiçbir şey kurulmadı.
en.Silent=EasyPeek cannot be installed silently: you must read and accept the agreement on screen. Nothing was installed.
tr.Shortcuts=Kısayollar:
en.Shortcuts=Shortcuts:
tr.Desktop=Masaüstüne kısayol ekle
en.Desktop=Add a desktop shortcut
tr.StartMenu=Başlat menüsüne kısayol ekle
en.StartMenu=Add a Start menu shortcut
tr.Startup=Açılış:
en.Startup=Startup:
tr.Autostart=Windows açılınca EasyPeek'i sağ altta başlat
en.Autostart=Start EasyPeek in the tray when Windows starts
tr.Cleanup=Temizlik:
en.Cleanup=Cleanup:
tr.OldSetups=Eski kurulum dosyalarını sil:
en.OldSetups=Delete old setup files:
tr.Settings=EasyPeek ayarların da silinsin mi?
en.Settings=Do you also want to delete your EasyPeek settings?

[Tasks]
; Her seçeneğin iki satırı var, yalnızca biri görünür: işaretli gelen ve "_yok" ile biten
; işaretsiz gelen. Hangisinin görüneceğini şu anki durum belirler.
Name: "masaustu"; Description: "{cm:Desktop}"; GroupDescription: "{cm:Shortcuts}"; Check: WantsShortcut('{userdesktop}')
Name: "masaustu_yok"; Description: "{cm:Desktop}"; GroupDescription: "{cm:Shortcuts}"; Flags: unchecked; Check: not WantsShortcut('{userdesktop}')
Name: "menu"; Description: "{cm:StartMenu}"; GroupDescription: "{cm:Shortcuts}"; Check: WantsShortcut('{userprograms}')
Name: "menu_yok"; Description: "{cm:StartMenu}"; GroupDescription: "{cm:Shortcuts}"; Flags: unchecked; Check: not WantsShortcut('{userprograms}')
Name: "acilis"; Description: "{cm:Autostart}"; GroupDescription: "{cm:Startup}"; Check: HasAutostart
Name: "acilis_yok"; Description: "{cm:Autostart}"; GroupDescription: "{cm:Startup}"; Flags: unchecked; Check: not HasAutostart
; Yalnızca bu dosyanın yanında daha eski bir kurulum dosyası varsa görünür ve işaretli gelir.
Name: "eskiler"; Description: "{cm:OldSetups} {code:OldSetups}"; GroupDescription: "{cm:Cleanup}"; Check: HasOldSetups

[Files]
; Metinler GitHub'dakiyle aynı dosyadır, programa gömülü olan da budur.
Source: "EULA.tr.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "EULA.en.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "THIRD-PARTY-LICENSES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Exe}"; DestDir: "{app}"; DestName: "EasyPeek.exe"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\EasyPeek"; Filename: "{app}\EasyPeek.exe"; Tasks: menu or menu_yok
Name: "{userdesktop}\EasyPeek"; Filename: "{app}\EasyPeek.exe"; Tasks: masaustu or masaustu_yok

; İşareti kaldırılan kısayol silinir.
[InstallDelete]
Type: files; Name: "{userprograms}\EasyPeek.lnk"; Tasks: not (menu or menu_yok)
Type: files; Name: "{userdesktop}\EasyPeek.lnk"; Tasks: not (masaustu or masaustu_yok)

[Run]
Filename: "{app}\EasyPeek.exe"; Description: "{cm:LaunchProgram,EasyPeek}"; Flags: nowait postinstall skipifsilent

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';

type
  TUtc = record
    Year, Month, DayOfWeek, Day, Hour, Minute, Second, Milliseconds: Word;
  end;

var
  Page: TWizardPage;
  ReadBox, RiskBox: TNewCheckBox;
  NextLeft, NextWidth, CancelLeft, CancelWidth: Integer;

procedure GetSystemTime(var T: TUtc);
  external 'GetSystemTime@kernel32.dll stdcall';

{ İlk kurulumda ve bu seçeneği hiç sormamış bir sürümden (0.1.1 ve öncesi) gelirken işaretli.
  Sonrasında kısayol duruyorsa işaretli: silinen kısayol güncellemeyle geri gelmez. }
function WantsShortcut(Folder: String): Boolean;
var
  Installed: String;
  Old, Asks: Int64;
begin
  Result := FileExists(ExpandConstant(Folder) + '\EasyPeek.lnk') or
    not RegQueryStringValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\' +
      '{A6B0B1F2-6B0C-4C5B-9B52-6D1B1E7E5A41}_is1', 'DisplayVersion', Installed) or
    (StrToVersion(Installed, Old) and StrToVersion('0.1.2', Asks) and (ComparePackedVersion(Old, Asks) < 0));
end;

{ Programdaki "Windows açılınca başlat" kutusuyla aynı kayıt. }
function HasAutostart: Boolean;
begin
  Result := RegValueExists(HKCU, RunKey, 'EasyPeek');
end;

{ Tarayıcının verdiği adlar: EasyPeek-Kurulum-x64.exe, "... (1).exe" ya da "...(1).exe". }
function IsSetupName(Name: String): Boolean;
var
  Middle: String;
  I: Integer;
begin
  Name := Lowercase(Name);
  Result := (Pos('easypeek-kurulum-x64', Name) = 1) and (ExtractFileExt(Name) = '.exe');
  if not Result then
    exit;
  Middle := Trim(Copy(Name, 21, Length(Name) - 24));
  if Middle = '' then
    exit;
  Result := (Length(Middle) > 2) and (Middle[1] = '(') and (Middle[Length(Middle)] = ')');
  for I := 2 to Length(Middle) - 1 do
    if (Middle[I] < '0') or (Middle[I] > '9') then
      Result := False;
end;

{ Bu kurulumun yanındaki daha eski kurulum dosyaları. Başka klasöre bakılmaz; adı ya da
  sürümü uymayan dosya listeye girmez. Remove doğruysa bulunanlar silinir. }
function FindOldSetups(Remove: Boolean): String;
var
  F: TFindRec;
  Dir: String;
  Mine, Other: Int64;
begin
  Result := '';
  Dir := ExpandConstant('{src}\');
  if not StrToVersion('{#Version}', Mine) then
    exit;
  if FindFirst(Dir + 'EasyPeek-Kurulum-x64*.exe', F) then
  try
    repeat
      if (F.Attributes and FILE_ATTRIBUTE_DIRECTORY = 0) and IsSetupName(F.Name) and
        (CompareText(Dir + F.Name, ExpandConstant('{srcexe}')) <> 0) and
        GetPackedVersion(Dir + F.Name, Other) and (ComparePackedVersion(Other, Mine) < 0) then begin
        if Result <> '' then
          Result := Result + ', ';
        Result := Result + F.Name;
        if Remove and not DeleteFile(Dir + F.Name) then
          Log('Eski kurulum dosyası silinemedi: ' + F.Name);
      end;
    until not FindNext(F);
  finally
    FindClose(F);
  end;
end;

function OldSetups(Param: String): String;
begin
  Result := FindOldSetups(False);
end;

function HasOldSetups: Boolean;
begin
  Result := FindOldSetups(False) <> '';
end;

{ Onay ekranda verilir. Sessiz kurulumda ekran yoktur, bu yüzden kurulum da yoktur. }
function InitializeSetup: Boolean;
begin
  Result := not WizardSilent;
  if not Result then
    SuppressibleMsgBox(CustomMessage('Silent'), mbError, MB_OK, IDOK);
end;

function EulaFile: String;
begin
  Result := 'EULA.' + ActiveLanguage + '.md';
end;

function EulaText: String;
var
  Raw: AnsiString;
begin
  if not LoadStringFromFile(ExpandConstant('{tmp}\') + EulaFile, Raw) then
    RaiseException(EulaFile);
  Result := #10 + UTF8Decode(Raw);
  StringChangeEx(Result, #10 + '## ', #10, True);
  StringChangeEx(Result, #10 + '# ', #10, True);
  Delete(Result, 1, 1);
  StringChangeEx(Result, #10, #13#10, True);
end;

function Agreed: Boolean;
begin
  Result := ReadBox.Checked and RiskBox.Checked;
end;

procedure BoxClick(Sender: TObject);
begin
  WizardForm.NextButton.Enabled := Agreed;
end;

function AddBox(Text: String; Top: Integer): TNewCheckBox;
begin
  Result := TNewCheckBox.Create(Page);
  Result.Parent := Page.Surface;
  Result.Caption := Text;
  Result.Checked := False;
  Result.SetBounds(0, Top, Page.SurfaceWidth, ScaleY(22));
  Result.Anchors := [akLeft, akRight, akBottom];
  Result.OnClick := @BoxClick;
end;

procedure InitializeWizard;
var
  Memo: TNewMemo;
begin
  ExtractTemporaryFile(EulaFile);
  Page := CreateCustomPage(wpWelcome, CustomMessage('PageTitle'), CustomMessage('PageText'));
  RiskBox := AddBox(CustomMessage('Risk'), Page.SurfaceHeight - ScaleY(24));
  ReadBox := AddBox(CustomMessage('Read'), Page.SurfaceHeight - ScaleY(50));
  ReadBox.TabOrder := 1;
  RiskBox.TabOrder := 2;
  Memo := TNewMemo.Create(Page);
  Memo.Parent := Page.Surface;
  Memo.SetBounds(0, 0, Page.SurfaceWidth, Page.SurfaceHeight - ScaleY(60));
  Memo.Anchors := [akLeft, akTop, akRight, akBottom];
  Memo.ReadOnly := True;
  Memo.ScrollBars := ssVertical;
  Memo.Font.Size := 12;
  Memo.Text := EulaText;
  Memo.TabOrder := 0;

  NextLeft := WizardForm.NextButton.Left;
  NextWidth := WizardForm.NextButton.Width;
  CancelLeft := WizardForm.CancelButton.Left;
  CancelWidth := WizardForm.CancelButton.Width;
end;

procedure CurPageChanged(CurPageID: Integer);
var
  Right, Wide: Integer;
begin
  if CurPageID = Page.ID then begin
    Right := CancelLeft + CancelWidth;
    Wide := ScaleX(245);
    WizardForm.CancelButton.SetBounds(Right - Wide, WizardForm.CancelButton.Top, Wide, WizardForm.CancelButton.Height);
    WizardForm.NextButton.SetBounds(Right - 2 * Wide - ScaleX(8), WizardForm.NextButton.Top, Wide, WizardForm.NextButton.Height);
    WizardForm.CancelButton.Caption := CustomMessage('Reject');
    WizardForm.NextButton.Caption := CustomMessage('Accept');
    WizardForm.NextButton.Enabled := Agreed;
  end else begin
    WizardForm.CancelButton.SetBounds(CancelLeft, WizardForm.CancelButton.Top, CancelWidth, WizardForm.CancelButton.Height);
    WizardForm.NextButton.SetBounds(NextLeft, WizardForm.NextButton.Top, NextWidth, WizardForm.NextButton.Height);
    WizardForm.CancelButton.Caption := SetupMessage(msgButtonCancel);
  end;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := (CurPageID <> Page.ID) or Agreed;
end;

{ Sayfa bir şekilde atlansa bile onaysız hiçbir dosya kopyalanmaz. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  if not Agreed then
    Result := CustomMessage('Rejected');
end;

procedure CancelButtonClick(CurPageID: Integer; var Cancel, Confirm: Boolean);
var
  Text: String;
begin
  if CurPageID = Page.ID then begin
    Confirm := False;
    Text := 'Rejected';
    if WizardForm.PrevAppDir <> '' then
      Text := 'RejectedUpdate';
    SuppressibleMsgBox(CustomMessage(Text), mbInformation, MB_OK, IDOK);
  end;
end;

{ Onay ancak kurulum tamamlanınca yazılır; yarıda kesilen kurulum iz bırakmaz. }
procedure CurStepChanged(CurStep: TSetupStep);
var
  T: TUtc;
  Dir, Date: String;
begin
  if CurStep <> ssPostInstall then
    exit;
  GetSystemTime(T);
  Date := Format('%.4d-%.2d-%.2dT%.2d:%.2d:%.2dZ', [T.Year, T.Month, T.Day, T.Hour, T.Minute, T.Second]);
  Dir := ExpandConstant('{userappdata}\EasyPeek');
  if not ForceDirectories(Dir) or not SaveStringToFile(Dir + '\kabul.toml',
    'eula_version = "{#EulaVersion}"' + #10 +
    'eula_sha256 = "' + GetSHA256OfFile(ExpandConstant('{tmp}\') + EulaFile) + '"' + #10 +
    'accepted_utc = "' + Date + '"' + #10 +
    'easypeek_version = "{#Version}"' + #10 +
    'mechanism = {#Mechanism}' + #10, False) then
    Log('Onay kaydedilemedi; program ilk açılışta yeniden soracak.');
  if WizardIsTaskSelected('acilis') or WizardIsTaskSelected('acilis_yok') then
    RegWriteStringValue(HKCU, RunKey, 'EasyPeek', ExpandConstant('"{app}\EasyPeek.exe" --gizli'))
  else if HasAutostart then
    RegDeleteValue(HKCU, RunKey, 'EasyPeek');
  if WizardIsTaskSelected('eskiler') then
    FindOldSetups(True);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Command, Dir: String;
begin
  if CurUninstallStep = usUninstall then begin
    { Başka bir klasördeki taşınabilir kopyanın başlangıç kaydına dokunma. }
    if RegQueryStringValue(HKCU, RunKey, 'EasyPeek', Command) then
      if Pos(Lowercase(ExpandConstant('"{app}\EasyPeek.exe"')), Lowercase(Command)) = 1 then
        RegDeleteValue(HKCU, RunKey, 'EasyPeek');
  end else if CurUninstallStep = usPostUninstall then begin
    Dir := ExpandConstant('{userappdata}\EasyPeek');
    DeleteFile(Dir + '\kabul.toml');
    if DirExists(Dir) and not RemoveDir(Dir) then
      if SuppressibleMsgBox(CustomMessage('Settings'), mbConfirmation, MB_YESNO, IDNO) = IDYES then begin
        DeleteFile(Dir + '\easypeek.toml');
        DeleteFile(Dir + '\easypeek.bozuk.toml');
        RemoveDir(Dir);
      end;
  end;
end;
