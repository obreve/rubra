# Roteiro

Planos para a Rubra, em ordem aproximada de prioridade. Nada aqui é promessa de data.
Sugestões são bem-vindas nas [issues](https://github.com/obreve/rubra/issues).

## Próximas versões (0.x)

- [ ] **Compilador nativo** (`rubra --compilar programa.rubra`): gerar um executável a partir do
      programa, com Cranelift. A saída e os erros precisam ser idênticos aos do interpretador.
- [ ] **Bibliotecas** (`importe`): sistema de módulos, primeiro com bibliotecas escritas em Rubra
      (`importe "calculos.rubra"`), depois bibliotecas nativas.
- [ ] Biblioteca `matematica`: `raizQuadrada`, `potencia`, `arredondar` e outras.
- [ ] Biblioteca `data`: datas no formato brasileiro e operações com dias, meses e anos.
- [ ] Biblioteca `moeda`: valores em reais com precisão exata (centavos), sem erros de arredondamento.
- [ ] Operações com textos: tamanho, pedaço, maiúsculas e minúsculas, busca.
- [ ] Conversões entre tipos: texto para número e número para texto.
- [ ] `pare` e `continue` em laços.

## Ferramentas

- [ ] **Rubra no navegador** (WebAssembly): um ambiente para escrever e executar programas sem
      instalar nada, pensado para computadores de escola.
- [ ] Destaque de sintaxe para editores (VS Code e outros).
- [ ] Assinatura digital do instalador do Windows e notarização no macOS.

## Rumo à 1.0.0

- [ ] Sintaxe revisada e congelada.
- [ ] Especificação da linguagem.
- [ ] Manual completo, com exercícios.

## Ideias para depois

- **Rubra Mundo**: ambiente visual 3D, separado da linguagem, controlado por programas Rubra.
