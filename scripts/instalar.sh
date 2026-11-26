#!/bin/sh
# Instala a Rubra no macOS ou no Linux.
#
# Uso:
#   curl -fsSL https://github.com/obreve/rubra/releases/latest/download/instalar.sh | sh
#
# Opções (variáveis de ambiente):
#   RUBRA_VERSAO=v0.1.0   instala uma versão específica (padrão: a mais recente)
#   RUBRA_DESTINO=pasta   onde colocar o executável (padrão: ~/.local/bin)

set -eu

REPOSITORIO="obreve/rubra"
DESTINO="${RUBRA_DESTINO:-$HOME/.local/bin}"
VERSAO="${RUBRA_VERSAO:-}"

erro() {
    printf 'Erro: %s\n' "$1" >&2
    exit 1
}

# Sistema e processador.
sistema=$(uname -s)
processador=$(uname -m)

case "$sistema" in
    Darwin)
        pacote="rubra-macos-universal"
        ;;
    Linux)
        case "$processador" in
            x86_64 | amd64) pacote="rubra-linux-x64" ;;
            aarch64 | arm64) pacote="rubra-linux-arm64" ;;
            *) erro "processador $processador ainda não é suportado no Linux. Veja https://github.com/$REPOSITORIO" ;;
        esac
        ;;
    *)
        erro "sistema $sistema não suportado por este script. No Windows, use o instalador em https://github.com/$REPOSITORIO/releases/latest"
        ;;
esac

if [ -n "$VERSAO" ]; then
    url="https://github.com/$REPOSITORIO/releases/download/$VERSAO/$pacote.tar.gz"
else
    url="https://github.com/$REPOSITORIO/releases/latest/download/$pacote.tar.gz"
fi

# Ferramenta de download.
if command -v curl >/dev/null 2>&1; then
    baixar() { curl -fsSL "$1" -o "$2"; }
elif command -v wget >/dev/null 2>&1; then
    baixar() { wget -q "$1" -O "$2"; }
else
    erro "é preciso ter curl ou wget instalado."
fi

temporario=$(mktemp -d)
trap 'rm -rf "$temporario"' EXIT INT TERM

printf 'Baixando %s...\n' "$pacote"
baixar "$url" "$temporario/rubra.tar.gz" || erro "não foi possível baixar $url"
tar -xzf "$temporario/rubra.tar.gz" -C "$temporario"

mkdir -p "$DESTINO"
cp "$temporario/$pacote/rubra" "$DESTINO/rubra"
chmod +x "$DESTINO/rubra"

# No macOS, remove a marca de "baixado da internet", se houver.
if [ "$sistema" = "Darwin" ]; then
    xattr -d com.apple.quarantine "$DESTINO/rubra" 2>/dev/null || true
fi

printf '\nRubra instalada em %s/rubra\n' "$DESTINO"
"$DESTINO/rubra" --versao

# A pasta está no PATH?
case ":$PATH:" in
    *":$DESTINO:"*)
        printf '\nPronto! Teste com: rubra --ajuda\n'
        ;;
    *)
        case "${SHELL:-}" in
            */zsh) perfil="$HOME/.zshrc" ;;
            */bash) perfil="$HOME/.bashrc" ;;
            *) perfil="$HOME/.profile" ;;
        esac
        printf '\nFalta um passo: a pasta %s não está no PATH.\n' "$DESTINO"
        printf 'Rode o comando abaixo e abra um terminal novo:\n\n'
        printf '  echo '\''export PATH="%s:$PATH"'\'' >> %s\n\n' "$DESTINO" "$perfil"
        ;;
esac
