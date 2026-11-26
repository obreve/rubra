# Desenvolvimento

## Preparar o ambiente

1. Instale o Rust: https://rustup.rs
   - **Windows:** aceite a instalação das ferramentas de compilação do Visual Studio (C++).
   - **macOS:** instale as ferramentas da Apple com `xcode-select --install`.
   - **Linux:** instale `build-essential` (Debian/Ubuntu) ou equivalente.
2. Clone o repositório:

   ```sh
   git clone https://github.com/obreve/rubra.git
   cd rubra
   ```

A Rubra não tem dependências externas: o Rust é tudo o que é preciso.

## Comandos do dia a dia

| Comando | O que faz |
|---|---|
| `cargo build --release` | Compila; o executável fica em `target/release/rubra` |
| `cargo run -- exemplos/inicio.rubra` | Compila e executa um programa |
| `cargo test` | Roda todos os testes |
| `cargo clippy --all-targets` | Análise estática |
| `cargo fmt` | Formata o código |

## Como a Rubra funciona

```text
código-fonte → lexer → parser → verificador → interpretador
```

| Arquivo | Responsabilidade |
|---|---|
| `src/token.rs` | Tokens e palavras-chave |
| `src/lexer.rs` | Texto → tokens: vírgula decimal, acentos, interpolação, erros de escrita |
| `src/ast.rs` | Árvore sintática |
| `src/parser.rs` | Tokens → árvore: precedência, blocos, mensagens de sintaxe |
| `src/verificador.rs` | Erros de nomes e de tipos, encontrados antes de executar |
| `src/interpretador.rs` | Execução: tipos, escopos, listas, rotinas, funções, `pergunte` |
| `src/valor.rs` | Valores em execução e formatação brasileira |
| `src/diagnostico.rs` | Mensagens de erro com linha, coluna, trecho e marcador |
| `src/lib.rs` | API da biblioteca: `preparar` e `rodar` |
| `src/main.rs` | Linha de comando |

## Testes

| Arquivo | O que testa |
|---|---|
| `tests/lexer.rs` | Tokens, números, acentos, interpolação, erros de escrita |
| `tests/parser_expressoes.rs` | Precedência e expressões |
| `tests/parser_comandos.rs` | Declarações, atribuições, `mostre` |
| `tests/parser_estruturas.rs` | Condições, laços, listas, rotinas e funções |
| `tests/verificador.rs` | Erros encontrados antes de executar |
| `tests/interpretador.rs` | Execução e erros de execução |
| `tests/exemplos.rs` | Todos os programas de `exemplos/` |
| `tests/cli.rs` | A linha de comando `rubra` |

Ao corrigir um erro, escreva primeiro um teste que o reproduza.

## Site e manual

A pasta `site/` contém o site (`index.html`) e o manual (`site/manual/`). São arquivos estáticos:
abra no navegador para ver. A página inicial consulta a API do GitHub para mostrar a versão mais
recente e sugere o download de acordo com o sistema do visitante.

Regra de estilo do projeto: nenhum elemento com barra de rolagem própria; só a barra do navegador.

## Instalador do Windows

Requer o [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`winget install JRSoftware.InnoSetup`).

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1
```

Para 32 bits: `rustup target add i686-pc-windows-msvc` e acrescente
`-Alvo i686-pc-windows-msvc -Arquitetura x86`.
