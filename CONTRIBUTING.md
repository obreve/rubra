# Como contribuir

Obrigado pelo interesse na Rubra! Contribuições de todo tipo são bem-vindas: relatos de erro,
sugestões, exemplos, melhorias no manual e código.

## Relatar um erro ou sugerir algo

Abra uma [issue](https://github.com/obreve/rubra/issues/new/choose). Para erros, inclua:

- o programa `.rubra` (o menor possível que mostre o problema);
- o que você esperava e o que aconteceu (copie a mensagem de erro inteira);
- a versão (`rubra --versao`) e o sistema (Windows, macOS ou Linux).

## Princípios da linguagem

Antes de propor mudanças na linguagem, considere os princípios da Rubra:

1. **É uma linguagem para ensinar.** Clareza vale mais que concisão.
2. **Símbolos para matemática; português para estruturas.**
3. **Mensagens de erro são parte da linguagem.** Todo erro deve dizer o que aconteceu, onde, e
   como corrigir, em português claro.
4. **Notação brasileira:** vírgula decimal e `;` como separador.
5. **Sem esconder conceitos:** tipos, escopo e parâmetros continuam explícitos.

Mudanças de sintaxe são discutidas numa issue antes de qualquer código.

## Enviar código

1. Leia o [guia de desenvolvimento](docs/desenvolvimento.md).
2. Crie um ramo a partir de `main`.
3. Faça mudanças pequenas e focadas, com testes.
4. Confira antes de enviar:

   ```sh
   cargo test
   cargo clippy --all-targets
   cargo fmt --check
   ```

5. Abra um pull request explicando o que muda e por quê.

### Convenções do código

- O código, os comentários, os testes e as mensagens são escritos em **português brasileiro**.
- Mensagens de erro novas precisam de um teste que confira o texto e a posição (linha e coluna).
- Recursos novos da linguagem precisam de exemplos no manual (`site/manual/`) e de uma entrada no
  [CHANGELOG.md](CHANGELOG.md), na seção "Não lançado".

## Licença das contribuições

Ao contribuir, você concorda que sua contribuição seja licenciada sob MIT ou Apache-2.0, como o
restante do projeto.
