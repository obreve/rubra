# Lançamento de versões

As versões são geradas e publicadas automaticamente pelo GitHub Actions
(`.github/workflows/versao.yml`). Não é preciso compilar nada no seu computador.

## Numeração

A Rubra segue o [versionamento semântico](https://semver.org/lang/pt-BR/):

- enquanto a versão for **0.x**, a linguagem está em desenvolvimento e a sintaxe pode mudar;
- um recurso novo sobe a versão menor: `0.1.0` → `0.2.0`;
- uma correção sobe a última casa: `0.1.0` → `0.1.1`;
- a **1.0.0** marca a linguagem estável. Depois dela, a versão maior só muda quando programas
  existentes podem deixar de funcionar;
- versões de teste levam sufixo e são publicadas como pré-lançamento: `1.0.0-beta.1`, `1.0.0-rc.1`.

## Passo a passo

1. No `CHANGELOG.md`, transforme a seção "Não lançado" na nova versão, com a data:

   ```markdown
   ## [0.2.0] - 2026-12-10
   ```

2. No `Cargo.toml`, atualize `version = "0.2.0"`.
3. Confira que tudo passa: `cargo test` e `cargo clippy --all-targets`.
4. Registre e envie:

   ```sh
   git add .
   git commit -m "Versão 0.2.0"
   git tag v0.2.0
   git push origin main --tags
   ```

5. Acompanhe em **Actions** no GitHub. Em cerca de 10 minutos, a versão aparece em **Releases** com:

   | Arquivo | Para |
   |---|---|
   | `rubra-windows-x64-setup.exe` / `rubra-windows-x64.zip` | Windows 64 bits |
   | `rubra-windows-x86-setup.exe` / `rubra-windows-x86.zip` | Windows 32 bits |
   | `rubra-macos-universal.tar.gz` | macOS Intel e Apple Silicon |
   | `rubra-linux-x64.tar.gz` / `rubra-linux-arm64.tar.gz` | Linux |
   | `instalar.sh` | Instalação no macOS e no Linux |
   | `SHA256SUMS.txt` | Somas de verificação |

   As notas da versão vêm da seção correspondente do `CHANGELOG.md`.

O site e o README não precisam ser alterados: os links apontam sempre para a versão mais recente
(`releases/latest/download/...`) e a página inicial busca o número da versão no GitHub.

Se a tag não corresponder à versão do `Cargo.toml`, a publicação para logo no início, com uma
mensagem explicando o motivo.
