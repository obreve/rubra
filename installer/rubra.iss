; Instalador da Rubra (Inno Setup 6).
; Gere com: powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1
; O script informa a versão, a arquitetura (x64 ou x86), o executável e o nome do arquivo.

#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif

#ifndef MyAppNumericVersion
  #define MyAppNumericVersion "0.1.0"
#endif

#ifndef MyArch
  #define MyArch "x64"
#endif

#ifndef MyExeSource
  #define MyExeSource "..\target\release\rubra.exe"
#endif

#ifndef MyOutputName
  #define MyOutputName "rubra-" + MyAppVersion + "-windows-" + MyArch + "-setup"
#endif

#define MyAppName "Rubra"
#define MyAppPublisher "Márcio Jesus de Morais"
#define MyAppURL "https://github.com/obreve/rubra"
#define MyAppExeName "rubra.exe"

[Setup]
AppId={{D82BC0EE-7788-47B3-A769-93B8872C5318}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={localappdata}\Programs\Rubra
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\release\installer
OutputBaseFilename={#MyOutputName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName={#MyAppName} {#MyAppVersion} ({#MyArch})
UninstallDisplayIcon={app}\{#MyAppExeName}
ChangesEnvironment=yes
LicenseFile=..\LICENSE-MIT
#if MyArch == "x64"
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription=Linguagem de programação educacional Rubra
VersionInfoProductName={#MyAppName}
VersionInfoProductVersion={#MyAppNumericVersion}
VersionInfoVersion={#MyAppNumericVersion}

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Files]
Source: "{#MyExeSource}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\NOTICE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\exemplos\*.rubra"; DestDir: "{app}\exemplos"; Flags: ignoreversion

[Code]

const
    EnvironmentKey = 'Environment';
    EnvironmentValue = 'Path';


function CaminhoExiste(
    Caminhos: string;
    Entrada: string
): Boolean;
begin
    Result :=
        Pos(
            ';' + LowerCase(Entrada) + ';',
            ';' + LowerCase(Caminhos) + ';'
        ) > 0;
end;


procedure AdicionarAoPath(
    Entrada: string
);
var
    Caminhos:
        string;
begin
    if not RegQueryStringValue(
        HKCU,
        EnvironmentKey,
        EnvironmentValue,
        Caminhos
    ) then
    begin
        Caminhos := '';
    end;

    if CaminhoExiste(
        Caminhos,
        Entrada
    ) then
    begin
        Exit;
    end;

    if Caminhos = '' then
    begin
        Caminhos :=
            Entrada;
    end
    else
    begin
        if
            Caminhos[
                Length(Caminhos)
            ] <> ';'
        then
        begin
            Caminhos :=
                Caminhos +
                ';';
        end;

        Caminhos :=
            Caminhos +
            Entrada;
    end;

    if not RegWriteExpandStringValue(
        HKCU,
        EnvironmentKey,
        EnvironmentValue,
        Caminhos
    ) then
    begin
        RaiseException(
            'Não foi possível adicionar a Rubra ao PATH do usuário.'
        );
    end;
end;


function RemoverEntradaPath(
    Caminhos: string;
    Entrada: string
): string;
var
    ComSeparadores:
        string;

    Procurado:
        string;

    Posicao:
        Integer;
begin
    ComSeparadores :=
        ';' +
        Caminhos +
        ';';

    Procurado :=
        ';' +
        Entrada +
        ';';

    Posicao :=
        Pos(
            LowerCase(Procurado),
            LowerCase(ComSeparadores)
        );

    if
        Posicao >
        0
    then
    begin
        Delete(
            ComSeparadores,
            Posicao + 1,
            Length(Entrada) + 1
        );
    end;

    if
        (Length(ComSeparadores) > 0) and
        (ComSeparadores[1] = ';')
    then
    begin
        Delete(
            ComSeparadores,
            1,
            1
        );
    end;

    if
        (Length(ComSeparadores) > 0) and
        (
            ComSeparadores[
                Length(ComSeparadores)
            ] = ';'
        )
    then
    begin
        Delete(
            ComSeparadores,
            Length(ComSeparadores),
            1
        );
    end;

    Result :=
        ComSeparadores;
end;


procedure RemoverDoPath(
    Entrada: string
);
var
    Caminhos:
        string;

    NovosCaminhos:
        string;
begin
    if not RegQueryStringValue(
        HKCU,
        EnvironmentKey,
        EnvironmentValue,
        Caminhos
    ) then
    begin
        Exit;
    end;

    if not CaminhoExiste(
        Caminhos,
        Entrada
    ) then
    begin
        Exit;
    end;

    NovosCaminhos :=
        RemoverEntradaPath(
            Caminhos,
            Entrada
        );

    RegWriteExpandStringValue(
        HKCU,
        EnvironmentKey,
        EnvironmentValue,
        NovosCaminhos
    );
end;


procedure CurStepChanged(
    CurStep: TSetupStep
);
begin
    if
        CurStep =
        ssPostInstall
    then
    begin
        AdicionarAoPath(
            ExpandConstant(
                '{app}'
            )
        );
    end;
end;


procedure CurUninstallStepChanged(
    CurUninstallStep: TUninstallStep
);
begin
    if
        CurUninstallStep =
        usUninstall
    then
    begin
        RemoverDoPath(
            ExpandConstant(
                '{app}'
            )
        );
    end;
end;