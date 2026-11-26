# Rubra: contexto para o Claude Code

Rubra é uma linguagem de programação **educacional** em português brasileiro, criada por
Márcio Jesus de Morais para ensinar algoritmos. Implementada em Rust. O público são estudantes iniciantes: **mensagens de erro didáticas são a
prioridade número um**.

> Princípio: símbolos para conceitos matemáticos; português para estruturas algorítmicas.

## Regras de trabalho (do autor)

1. Sempre que alterar código, mostrar ao autor **todos os arquivos alterados, completos**.
2. Trabalhar em etapas pequenas e testáveis; `cargo test` e `cargo clippy --all-targets` limpos ao fim de cada etapa.
3. Preservar as sintaxes consolidadas (abaixo). Mudanças de sintaxe só com aprovação do autor.
4. Manter o português brasileiro em tudo: palavras-chave, mensagens, nomes no código-fonte, comentários.
5. Evitar mudanças grandes de arquitetura sem necessidade.
6. O autor não gosta de barras de rolagem internas em páginas web: só a barra do navegador.
7. A Rubra existe só em Rust. Não mencionar nem recriar implementações anteriores.

## Sintaxe consolidada

- Tipos: `inteiro`, `real`, `texto`, `logico`; listas: `lista inteiro numeros <- [10; 20; 30]`.
- Atribuição `<-`; igualdade `=` (nunca `==`).
- **Vírgula decimal** (`8,5`); ponto decimal é erro. Separador de parâmetros, argumentos e itens: `;`.
- Fim de instrução: quebra de linha (exceto dentro de `( )` e `[ ]`).
- Condições: `se c { } caso c { } caso contrario { }`. **Não existe `senao`.**
- Laços: `contando i de 1 ate 10 { }`, `contando i de 10 ate 1 decrescendo { }`, `enquanto c { }`,
  `repita { } ate que c`, `para cada x em lista { }`. Nunca `para i de`.
- Listas começam no índice **1**. `adicione v em lista`, `insira v na posicao 2 de lista`, `remova lista[2]`, `tamanho(lista)`.
- `rotina nome requer (texto a; lista itens) { }` (sem retorno; `devolva` sozinho sai);
  `funcao nome requer (real a; real b) resulta em real { devolva a + b }`.
- Parâmetros são cópias; `altera` devolve o valor para a variável de quem chamou.
- `/` sempre resulta em real; `div` é divisão inteira; `%` resto.
- Interpolação: `"Aluno: {nome}"` (só nomes de variáveis); `{{` e `}}` para chaves literais.
- Nomes sem acento e com diferença entre maiúsculas e minúsculas; palavras-chave aceitam acento (`não` = `nao`).
- Cada bloco `{ }` tem seu escopo; rotinas/funções veem globais, não locais de quem chama.
- Histórico: `CHANGELOG.md`. Manual: `site/manual/manual.html`. Roteiro: `ROADMAP.md`.

## Arquitetura

```text
fonte → lexer.rs → parser.rs (ast.rs) → verificador.rs → interpretador.rs
```

- `diagnostico.rs`: erros com linha, coluna, trecho e `^`. Erros de sintaxe: "Erro de sintaxe na linha…";
  demais: "Erro na linha…". Colunas contam caracteres, não bytes.
- `verificador.rs`: checagem estática de nomes e tipos, conservadora (tipo desconhecido = não acusa).
  Usa as mesmas mensagens e posições do interpretador (`interpretador::mensagem_conversao`).
- `lib.rs`: `preparar(fonte)` (parse + verificação) e `rodar(fonte, entrada)` (usado nos testes;
  roda numa thread com pilha de 512 MB por causa da recursão).
- Sem dependências externas até agora.

## Testes

- `cargo test`: 198 testes (lexer, parser, verificador, interpretador, exemplos, linha de comando).
- `exemplos/`: todos verificados por `tests/exemplos.rs`.

## Próximo objetivo: compilador nativo

Comando planejado: `rubra --compilar programa.rubra` → executável nativo (`programa` / `programa.exe`).

Plano sugerido, em etapas pequenas:

1. **Runtime em Rust** (`src/runtime/` ou crate `rubra-runtime`): funções chamadas pelo código gerado
   para texto (interpolação, concatenação, formatação com vírgula), listas (criar, copiar, acessar
   com conferência de posição 1..n, adicionar, inserir, remover), `pergunte` e erros de execução
   **com a mesma mensagem e a mesma posição do interpretador** (passar linha/coluna como argumentos).
2. **Geração de código com Cranelift** (`cranelift-codegen`, `cranelift-frontend`, `cranelift-module`,
   `cranelift-object`) a partir da AST já verificada. Começar por inteiros, reais, lógicos, `mostre`,
   `se`, laços e funções; depois textos e listas.
3. **Ligação**: objeto gerado + runtime → executável. Avaliar embutir o `lld` para não exigir
   ferramentas do sistema; no macOS, assinar ad-hoc (`codesign -s -` ou crate `apple-codesign`).
4. **Teste diferencial**: para cada programa dos testes e de `exemplos/`, a saída do executável compilado
   deve ser idêntica à do interpretador (mesma saída, mesmo erro, mesma linha/coluna).
5. O interpretador continua sendo o modo padrão (`rubra programa.rubra`); compilar é um recurso extra.

Alternativa mais simples já discutida com o autor: `rubra --empacotar programa.rubra`, que gera um
executável com o interpretador e o programa embutidos.

## Versões

Versionamento semântico, na fase 0.x (linguagem em desenvolvimento). Versão atual: **0.1.0**.
Recurso novo: sobe a versão menor (0.2.0); só correções: sobe a última casa (0.1.1).
A 1.0.0 só sai com aprovação do autor. A versão fica só no `Cargo.toml`.
Cada versão nova ganha uma entrada no `CHANGELOG.md`.

## Repositório e distribuição

- GitHub: https://github.com/obreve/rubra. Licença: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).
- Documentação: `README.md` (vitrine), `CONTRIBUTING.md`, `docs/desenvolvimento.md`, `docs/lancamento.md`.
- Toda mudança visível ganha uma linha no `CHANGELOG.md`, seção "Não lançado".
- Versões: `git tag vX.Y.Z` dispara `.github/workflows/versao.yml`, que publica, com nomes fixos:
  Windows x64 e x86 (instalador e zip), macOS universal, Linux x64 e arm64 (musl, estático),
  `instalar.sh` e `SHA256SUMS.txt`. A tag precisa ser igual à versão do `Cargo.toml`.
- Site: `site/` (página inicial e manual). A página busca a última versão na API do GitHub e
  usa links `releases/latest/download/...`, que nunca precisam ser atualizados.
- Instalador Windows: `scripts/build-installer.ps1` (Inno Setup 6, parâmetros `-Alvo`, `-Arquitetura`, `-NomeFixo`).
