<h1 align="center">{R} Rubra</h1>

<p align="center">
  <strong>Linguagem de programação educacional em português brasileiro.</strong><br>
  Símbolos para conceitos matemáticos; português para estruturas algorítmicas.
</p>

<p align="center">
  <a href="https://obreve.tec.br/rubra/">Site</a> ·
  <a href="https://obreve.tec.br/rubra/manual/manual.html">Manual</a> ·
  <a href="https://github.com/obreve/rubra/releases/latest">Download</a>
</p>

<p align="center">
  <img alt="Status: em desenvolvimento" src="https://img.shields.io/badge/status-em%20desenvolvimento-d94c4c">
  <a href="https://github.com/obreve/rubra/releases/latest"><img alt="Versão" src="https://img.shields.io/github/v/release/obreve/rubra?label=vers%C3%A3o&color=a82d2d"></a>
  <a href="https://github.com/obreve/rubra/actions/workflows/testes.yml"><img alt="Testes" src="https://github.com/obreve/rubra/actions/workflows/testes.yml/badge.svg"></a>
  <img alt="Feita em Rust" src="https://img.shields.io/badge/feita%20em-Rust-b7410e">
  <img alt="Plataformas" src="https://img.shields.io/badge/plataformas-Windows%20%7C%20macOS%20%7C%20Linux-555">
  <a href="#licença"><img alt="Licença MIT ou Apache-2.0" src="https://img.shields.io/badge/licen%C3%A7a-MIT%20ou%20Apache--2.0-2f6fb2"></a>
</p>

<p align="center">
  <a href="#um-programa-em-rubra">Exemplo</a> ·
  <a href="#por-que-rubra">Por que Rubra</a> ·
  <a href="#download">Download</a> ·
  <a href="#uso">Uso</a> ·
  <a href="#status">Status</a> ·
  <a href="#documentação">Documentação</a> ·
  <a href="#contribuindo">Contribuindo</a> ·
  <a href="#licença">Licença</a>
</p>

---

## Um programa em Rubra

```rubra
funcao calcularMedia requer (real nota1; real nota2) resulta em real {
    devolva (nota1 + nota2) / 2
}

texto aluno <- pergunte "Nome do aluno:"
real media <- calcularMedia(7,5; 8,75)

mostre "{aluno}, sua média é {media}"

se media >= 7 {
    mostre "Aprovado"
}
caso media >= 5 {
    mostre "Recuperação"
}
caso contrario {
    mostre "Reprovado"
}
```

E quando algo dá errado, a Rubra explica em português, apontando o lugar exato:

```text
Erro na linha 1, coluna 21.

1 | inteiro metade <- 7 / 2
                        ^

"metade" aceita apenas valores inteiros, mas recebeu real.

Dica: a divisão com / sempre resulta em real. Para dividir inteiros sem casas decimais, use div. Exemplo: 7 div 2 resulta em 3.
```

## Por que Rubra

- **Português de verdade.** `mostre`, `pergunte`, `se`, `caso contrario`, `contando`, `enquanto`, `rotina`, `funcao`. Palavras-chave aceitam acento (`não` = `nao`).
- **Notação brasileira.** Vírgula decimal (`8,5`) e `;` para separar parâmetros e itens de listas.
- **Sem esconder conceitos.** Tipos, escopo, listas, parâmetros, retorno e recursividade fazem parte da linguagem.
- **Erros que ensinam.** Mensagens com linha, coluna, trecho do código e dicas para enganos comuns (`==`, `8.5`, `senao`, `idade = 17`, `1 < x < 5`…). Erros de tipo aparecem antes de o programa executar.
- **Leve e rápida.** Um único executável de cerca de 600 KB, sem dependências.
- **Multiplataforma.** Windows (64 e 32 bits), macOS (Intel e Apple Silicon) e Linux (x64 e ARM64).

## Download

Os links abaixo sempre apontam para a versão mais recente.

### Windows

| | 64 bits | 32 bits |
|---|---|---|
| **Instalador** (recomendado) | [rubra-windows-x64-setup.exe](https://github.com/obreve/rubra/releases/latest/download/rubra-windows-x64-setup.exe) | [rubra-windows-x86-setup.exe](https://github.com/obreve/rubra/releases/latest/download/rubra-windows-x86-setup.exe) |
| **Portátil** (.zip) | [rubra-windows-x64.zip](https://github.com/obreve/rubra/releases/latest/download/rubra-windows-x64.zip) | [rubra-windows-x86.zip](https://github.com/obreve/rubra/releases/latest/download/rubra-windows-x86.zip) |

O instalador não pede permissão de administrador e adiciona a Rubra ao PATH.

### macOS e Linux

No terminal:

```sh
curl -fsSL https://github.com/obreve/rubra/releases/latest/download/instalar.sh | sh
```

Ou baixe o arquivo manualmente:

| Sistema | Arquivo |
|---|---|
| macOS (Intel e Apple Silicon) | [rubra-macos-universal.tar.gz](https://github.com/obreve/rubra/releases/latest/download/rubra-macos-universal.tar.gz) |
| Linux x64 | [rubra-linux-x64.tar.gz](https://github.com/obreve/rubra/releases/latest/download/rubra-linux-x64.tar.gz) |
| Linux ARM64 (Raspberry Pi e outros) | [rubra-linux-arm64.tar.gz](https://github.com/obreve/rubra/releases/latest/download/rubra-linux-arm64.tar.gz) |

As somas de verificação ficam em `SHA256SUMS.txt`, em cada [versão](https://github.com/obreve/rubra/releases).

### Compilar a partir do código-fonte

Requer o [Rust](https://rustup.rs). Veja [docs/desenvolvimento.md](docs/desenvolvimento.md).

```sh
git clone https://github.com/obreve/rubra.git
cd rubra
cargo build --release      # gera target/release/rubra
```

## Uso

```text
rubra arquivo.rubra              executa o programa
rubra --verificar arquivo.rubra  procura erros de sintaxe e de tipo sem executar
rubra --arvore arquivo.rubra     mostra como o programa foi entendido
rubra --versao                   mostra a versão
rubra --ajuda                    mostra a ajuda
```

A pasta [`exemplos/`](exemplos) tem dezenas de programas prontos para experimentar.

## Status

A Rubra está em **desenvolvimento** (versões 0.x): a linguagem já é usável, mas a sintaxe ainda pode
mudar entre versões. A **1.0.0** marcará a linguagem estável.

- **Pronto:** tipos, listas, condições, laços, rotinas, funções, recursividade, entrada e saída,
  verificação de tipos antes de executar, mensagens de erro didáticas.
- **Próximos passos:** veja o [ROADMAP.md](ROADMAP.md): compilador nativo, bibliotecas (`importe`),
  Rubra no navegador.
- **Histórico:** [CHANGELOG.md](CHANGELOG.md).

## Documentação

- [Manual da linguagem](https://obreve.tec.br/rubra/manual/manual.html) (código em [`site/manual/`](site/manual))
- [Desenvolvimento](docs/desenvolvimento.md): compilar, testar e entender a estrutura do código
- [Lançamento de versões](docs/lancamento.md): como publicar uma versão nova
- [Roteiro](ROADMAP.md) e [histórico de versões](CHANGELOG.md)

## Contribuindo

Sugestões, correções e relatos de erro são bem-vindos. Leia o [CONTRIBUTING.md](CONTRIBUTING.md) e
abra uma [issue](https://github.com/obreve/rubra/issues).

## Licença

A Rubra é licenciada, à sua escolha, sob:

- a [licença MIT](LICENSE-MIT), ou
- a [licença Apache, versão 2.0](LICENSE-APACHE).

Contribuições enviadas ao projeto são licenciadas da mesma forma, salvo indicação contrária.
Veja também o [NOTICE](NOTICE).

Criada por **Márcio Jesus de Morais**.
