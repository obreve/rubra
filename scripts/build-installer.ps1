# Gera o instalador da Rubra para Windows.
#
# Requisitos:
#   - Rust (https://rustup.rs)
#   - Inno Setup 6 (winget install JRSoftware.InnoSetup)
#
# Uso, na pasta do projeto:
#   powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1
#
# Windows de 32 bits:
#   rustup target add i686-pc-windows-msvc
#   powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1 -Alvo i686-pc-windows-msvc -Arquitetura x86
#
# -NomeFixo gera "rubra-windows-x64-setup.exe" (sem a versão no nome), usado nas versões do GitHub.

param(
    [string]$Alvo = "x86_64-pc-windows-msvc",
    [ValidateSet("x64", "x86")]
    [string]$Arquitetura = "x64",
    [switch]$NomeFixo
)

$ErrorActionPreference = "Stop"

$raiz = Split-Path -Parent $PSScriptRoot
$cargoToml = Join-Path $raiz "Cargo.toml"
$exe = Join-Path $raiz "target\$Alvo\release\rubra.exe"
$iss = Join-Path $raiz "installer\rubra.iss"

# 1. Versão, lida do Cargo.toml (ex.: 0.1.0 ou 1.0.0-beta.1).
$linhaVersao = Select-String -Path $cargoToml -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
if (-not $linhaVersao) {
    throw "Não foi possível ler a versão no Cargo.toml."
}
$versao = $linhaVersao.Matches[0].Groups[1].Value
# O Windows exige uma versão só com números (ex.: 1.0.0) nas propriedades do arquivo.
$versaoNumerica = ($versao -split '-')[0]

if ($NomeFixo) {
    $nomeSaida = "rubra-windows-$Arquitetura-setup"
} else {
    $nomeSaida = "rubra-$versao-windows-$Arquitetura-setup"
}

# 2. Testa e compila a Rubra.
Write-Host "Compilando a Rubra $versao para $Alvo..."
Push-Location $raiz
try {
    cargo test --release
    if ($LASTEXITCODE -ne 0) { throw "Os testes falharam. O instalador não foi gerado." }
    cargo build --release --target $Alvo
    if ($LASTEXITCODE -ne 0) { throw "A compilação falhou. Para 32 bits, rode antes: rustup target add $Alvo" }
}
finally {
    Pop-Location
}

if (-not (Test-Path $exe)) {
    throw "O arquivo $exe não foi encontrado."
}

# 3. Localiza o Inno Setup.
$candidatos = @(
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
)
$compilador = $candidatos | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $compilador) {
    throw @"
O compilador do Inno Setup 6 não foi encontrado.

Instale com:

winget install JRSoftware.InnoSetup
"@
}

# 4. Gera o instalador.
Write-Host "Gerando o instalador..."
& $compilador `
    "/DMyAppVersion=$versao" `
    "/DMyAppNumericVersion=$versaoNumerica" `
    "/DMyArch=$Arquitetura" `
    "/DMyExeSource=$exe" `
    "/DMyOutputName=$nomeSaida" `
    $iss
if ($LASTEXITCODE -ne 0) { throw "O Inno Setup não conseguiu gerar o instalador." }

Write-Host ""
Write-Host "Instalador gerado em release\installer\$nomeSaida.exe"
