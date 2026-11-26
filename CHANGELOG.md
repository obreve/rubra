# Histórico de versões

Todas as mudanças importantes da Rubra são registradas aqui.
O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e a numeração segue o
[versionamento semântico](https://semver.org/lang/pt-BR/). Enquanto a versão for 0.x, a linguagem
está em desenvolvimento e a sintaxe ainda pode mudar.

## [Não lançado]

## [0.1.0] - 2026-11-26

Primeira versão.

### Linguagem

- Tipos `inteiro`, `real`, `texto` e `logico`; listas tipadas (`lista inteiro numeros`), com índices a partir de 1.
- Números no formato brasileiro, com vírgula decimal (`8,5`); `;` separa parâmetros, argumentos e itens de listas.
- Atribuição com `<-` e igualdade com `=`.
- Operadores `+ - * / div %`; `/` sempre resulta em real e `div` faz a divisão inteira.
- Operadores lógicos `e`, `ou` e `nao`, com curto-circuito.
- Entrada com `pergunte` e saída com `mostre`; interpolação de variáveis em textos (`"Aluno: {nome}"`).
- Condições `se`, `caso` e `caso contrario`.
- Laços `contando` (com `decrescendo`), `enquanto`, `repita ... ate que` e `para cada`.
- Listas: `adicione`, `insira ... na posicao ... de`, `remova` e `tamanho`.
- `rotina` e `funcao`, com parâmetros, retorno (`resulta em`, `devolva`), parâmetros `altera` e recursividade.
- Escopo próprio para cada bloco `{ }`.
- Palavras-chave com ou sem acento (`não` = `nao`); nomes sem acento.

### Ferramentas

- `rubra arquivo.rubra` executa; `rubra --verificar` encontra erros de sintaxe e de tipo sem executar;
  `--arvore` e `--tokens` mostram como o programa foi entendido.
- Mensagens de erro em português, com linha, coluna, trecho do código e marcador, além de dicas
  para enganos comuns (`==`, `&&`, `8.5`, `senao`, `idade = 17`, `1 < x < 5` e outros).
- Erros de nomes e de tipos são encontrados antes de executar o programa.
- Executável único de cerca de 600 KB, sem dependências.
- Versões para Windows (64 e 32 bits, instalador e portátil), macOS (Intel e Apple Silicon) e
  Linux (x64 e ARM64), com script de instalação para macOS e Linux.
- Código aberto, sob as licenças MIT ou Apache-2.0.

[Não lançado]: https://github.com/obreve/rubra/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/obreve/rubra/releases/tag/v0.1.0
