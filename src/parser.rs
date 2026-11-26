//! Parser da Rubra: transforma tokens em árvore sintática.
//!
//! Precedência das expressões, da mais fraca para a mais forte:
//!
//! | Nível        | Operadores                  | Associatividade   |
//! |--------------|-----------------------------|-------------------|
//! | ou           | `ou`                        | esquerda          |
//! | e            | `e`                         | esquerda          |
//! | não          | `nao` (unário)              | direita           |
//! | igualdade    | `=` `!=`                    | não encadeia      |
//! | comparação   | `>` `<` `>=` `<=`           | não encadeia      |
//! | soma         | `+` `-`                     | esquerda          |
//! | produto      | `*` `/` `div` `%`           | esquerda          |
//! | unário       | `-` (unário)                | direita           |
//! | primário     | valores, nomes, `( )`, `[ ]`, chamadas, `pergunte` |
//!
//! Regras:
//! - `nao` vale para a comparação inteira: `nao idade > 18` = `nao (idade > 18)`.
//! - Comparações não encadeiam: `1 < x < 5` dá erro didático.
//! - A quebra de linha encerra a instrução, exceto dentro de `( )` e `[ ]`.
//! - `contando` é sempre crescente; para descer, use `decrescendo`.
//! - Rotinas e funções só podem ser declaradas fora de outros blocos.
//! - `devolva` fora de função/rotina e retorno incorreto são detectados antes de executar.

use std::collections::HashSet;
use std::rc::Rc;

use crate::ast::{
    Caso, Comando, Expressao, OperadorBinario, OperadorUnario, Parametro, Posicao, Programa,
    Subprograma, TipoComando, TipoDado, TipoExpressao, TipoParametro, TipoRetorno,
};
use crate::diagnostico::Diagnostico;
use crate::lexer::{self, normalizar};
use crate::token::{PalavraChave, TipoToken, Token};

type Resultado<T> = Result<T, Diagnostico>;

/// Analisa um programa completo.
pub fn analisar(fonte: &str) -> Resultado<Programa> {
    let tokens = lexer::analisar(fonte)?;
    Parser::novo(tokens)
        .programa()
        .map_err(Diagnostico::de_sintaxe)
}

/// Analisa uma única expressão (usado nos testes e no modo de diagnóstico).
pub fn analisar_expressao(fonte: &str) -> Resultado<Expressao> {
    analisar_expressao_interna(fonte).map_err(Diagnostico::de_sintaxe)
}

fn analisar_expressao_interna(fonte: &str) -> Resultado<Expressao> {
    let tokens = lexer::analisar(fonte)?;
    let mut parser = Parser::novo(tokens);
    parser.pular_quebras();
    let expressao = parser.expressao()?;
    parser.esperar_fim_da_instrucao()?;
    parser.pular_quebras();
    if !parser.verificar(&TipoToken::Fim) {
        return Err(parser.erro_aqui("Esperava apenas uma expressão."));
    }
    Ok(expressao)
}

pub struct Parser {
    tokens: Vec<Token>,
    posicao: usize,
    /// Quantos `(` e `[` estão abertos. Dentro deles, quebras de linha são ignoradas.
    aninhamento: usize,
    /// Quantos blocos `{ }` estão abertos.
    blocos: usize,
    /// Rotina ou função sendo lida: (nome, é função?).
    subprograma: Option<(String, bool)>,
}

impl Parser {
    pub fn novo(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            posicao: 0,
            aninhamento: 0,
            blocos: 0,
            subprograma: None,
        }
    }

    // ==================================================================
    // PROGRAMA E COMANDOS
    // ==================================================================

    pub fn programa(&mut self) -> Resultado<Programa> {
        let mut comandos = Vec::new();
        self.pular_quebras();

        while !self.verificar(&TipoToken::Fim) {
            if self.verificar(&TipoToken::FechaChave) {
                return Err(self.erro_aqui("Esta chave } não tem uma chave { correspondente."));
            }
            comandos.push(self.comando()?);
            self.esperar_fim_da_instrucao()?;
            self.pular_quebras();
        }

        Ok(Programa { comandos })
    }

    fn comando(&mut self) -> Resultado<Comando> {
        let token = self.atual().clone();
        let posicao = Posicao {
            linha: token.linha,
            coluna: token.coluna,
        };

        match &token.tipo {
            TipoToken::Palavra(PalavraChave::Inteiro)
            | TipoToken::Palavra(PalavraChave::Real)
            | TipoToken::Palavra(PalavraChave::Texto)
            | TipoToken::Palavra(PalavraChave::Logico) => self.declaracao_variavel(posicao),

            TipoToken::Palavra(PalavraChave::Lista) => self.declaracao_lista(posicao),

            TipoToken::Palavra(PalavraChave::Mostre) => {
                self.avancar();
                if self.fim_da_instrucao_a_seguir() {
                    return Err(self.erro_esperado(
                        "Depois de mostre, escreva o que deve ser mostrado. Exemplo: mostre \"Olá!\"",
                    ));
                }
                let valor = self.expressao()?;
                Ok(Comando {
                    tipo: TipoComando::Mostre(valor),
                    posicao,
                })
            }

            TipoToken::Palavra(PalavraChave::Se) => self.se(posicao),
            TipoToken::Palavra(PalavraChave::Contando) => self.contando(posicao),
            TipoToken::Palavra(PalavraChave::Enquanto) => self.enquanto(posicao),
            TipoToken::Palavra(PalavraChave::Repita) => self.repita(posicao),
            TipoToken::Palavra(PalavraChave::Para) => self.para_cada(posicao),
            TipoToken::Palavra(PalavraChave::Adicione) => self.adicione(posicao),
            TipoToken::Palavra(PalavraChave::Insira) => self.insira(posicao),
            TipoToken::Palavra(PalavraChave::Remova) => self.remova(posicao),
            TipoToken::Palavra(PalavraChave::Rotina) => self.subprograma(posicao, false),
            TipoToken::Palavra(PalavraChave::Funcao) => self.subprograma(posicao, true),
            TipoToken::Palavra(PalavraChave::Devolva) => self.devolva(posicao),
            TipoToken::Palavra(PalavraChave::Importe) => Err(self.erro_aqui(
                "O sistema de bibliotecas (importe) ainda não está disponível nesta versão da Rubra.",
            )),
            TipoToken::Palavra(PalavraChave::Contrario) => Err(self.erro_aqui(
                "contrario só aparece em caso contrario, logo depois do bloco de um se.",
            )),
            TipoToken::Palavra(PalavraChave::Ate) => Err(self.erro_aqui(
                "ate que só aparece logo depois do bloco de um repita: repita { ... } ate que condicao",
            )),

            TipoToken::Palavra(PalavraChave::Caso) => Err(self.erro_aqui(
                "caso só pode aparecer logo depois do bloco de um se.",
            )),

            TipoToken::Identificador(nome) => self.comando_com_nome(nome.clone(), posicao),

            _ => Err(self.erro_aqui(&format!(
                "Não entendi o comando iniciado por {}.",
                token.tipo.descrever()
            ))),
        }
    }

    /// `inteiro idade <- 16` ou `inteiro idade`
    fn declaracao_variavel(&mut self, posicao: Posicao) -> Resultado<Comando> {
        let tipo_dado = self.tipo_dado().expect("chamado apenas com um tipo");
        let nome = self.nome_declarado("variável", tipo_dado.nome())?;
        let valor = self.valor_inicial(&nome)?;
        Ok(Comando {
            tipo: TipoComando::DeclaracaoVariavel {
                tipo_dado,
                nome,
                valor,
            },
            posicao,
        })
    }

    /// `lista inteiro numeros <- [10; 20]` ou `lista inteiro numeros`
    fn declaracao_lista(&mut self, posicao: Posicao) -> Resultado<Comando> {
        self.avancar(); // lista

        if self.verificar(&TipoToken::Palavra(PalavraChave::Lista)) {
            return Err(self.erro_aqui(
                "A Rubra não permite listas dentro de listas. Escolha o tipo dos itens: inteiro, real, texto ou logico.",
            ));
        }

        let Some(tipo_elemento) = self.tipo_dado() else {
            let mut mensagem = String::from(
                "Depois de lista, informe o tipo dos itens: inteiro, real, texto ou logico. \
                 Exemplo: lista inteiro numeros",
            );
            if let TipoToken::Identificador(nome) = self.tipo_atual().clone() {
                mensagem.push_str(&format!(". Você quis dizer lista inteiro {nome}?"));
            }
            return Err(self.erro_aqui(&mensagem));
        };

        let nome = self.nome_declarado("lista", &format!("lista {}", tipo_elemento.nome()))?;
        let valor = self.valor_inicial(&nome)?;
        Ok(Comando {
            tipo: TipoComando::DeclaracaoLista {
                tipo_elemento,
                nome,
                valor,
            },
            posicao,
        })
    }

    /// Consome um tipo de dado (`inteiro`, `real`, `texto`, `logico`), se houver.
    fn tipo_dado(&mut self) -> Option<TipoDado> {
        let tipo = match self.tipo_atual() {
            TipoToken::Palavra(PalavraChave::Inteiro) => TipoDado::Inteiro,
            TipoToken::Palavra(PalavraChave::Real) => TipoDado::Real,
            TipoToken::Palavra(PalavraChave::Texto) => TipoDado::Texto,
            TipoToken::Palavra(PalavraChave::Logico) => TipoDado::Logico,
            _ => return None,
        };
        self.avancar();
        Some(tipo)
    }

    /// Nome logo após o tipo, com mensagens para palavras reservadas e nomes ausentes.
    fn nome_declarado(&mut self, oque: &str, depois_de: &str) -> Resultado<String> {
        match self.tipo_atual().clone() {
            TipoToken::Identificador(nome) => {
                self.avancar();
                Ok(nome)
            }
            TipoToken::Palavra(p) => Err(self.erro_aqui(&format!(
                "{} é uma palavra reservada da Rubra e não pode ser usada como nome de {oque}.",
                p.como_texto()
            ))),
            _ => {
                Err(self
                    .erro_esperado(&format!("Esperava o nome da {oque} depois de {depois_de}.")))
            }
        }
    }

    /// `<- valor` opcional depois do nome em uma declaração.
    fn valor_inicial(&mut self, nome: &str) -> Resultado<Option<Expressao>> {
        match self.tipo_atual() {
            TipoToken::Atribuicao => {
                self.avancar();
                Ok(Some(self.expressao()?))
            }
            TipoToken::Igual => Err(self.erro_aqui(&format!(
                "Para dar um valor inicial, use <- em vez de =. Exemplo: {nome} <- 10. \
                 Na Rubra, = serve para comparar."
            ))),
            _ => Ok(None),
        }
    }

    /// Instruções que começam por um nome: atribuição, atribuição em lista ou chamada.
    fn comando_com_nome(&mut self, nome: String, posicao: Posicao) -> Resultado<Comando> {
        if normalizar(&nome) == "senao" {
            return Err(self.erro_aqui(
                "A Rubra não usa senao. Para a alternativa final, escreva caso contrario { ... }",
            ));
        }

        self.avancar(); // nome

        match self.tipo_atual().clone() {
            TipoToken::Atribuicao => {
                self.avancar();
                let valor = self.expressao()?;
                Ok(Comando {
                    tipo: TipoComando::Atribuicao { nome, valor },
                    posicao,
                })
            }

            TipoToken::AbreColchete => {
                self.avancar();
                self.abrir();
                let indice = self.expressao()?;
                self.fechar(&TipoToken::FechaColchete, "Esperava ] depois do índice da lista.")?;
                if !self.verificar(&TipoToken::Atribuicao) {
                    return Err(self.erro_esperado(&format!(
                        "Esperava <- para guardar um valor nesta posição da lista. \
                         Exemplo: {nome}[1] <- 10. Para mostrar o item, use mostre {nome}[1]"
                    )));
                }
                self.avancar();
                let valor = self.expressao()?;
                Ok(Comando {
                    tipo: TipoComando::AtribuicaoLista {
                        nome,
                        indice,
                        valor,
                    },
                    posicao,
                })
            }

            TipoToken::AbreParenteses => {
                self.avancar();
                self.abrir();
                let argumentos = self.lista_de_expressoes(&TipoToken::FechaParenteses)?;
                self.fechar(
                    &TipoToken::FechaParenteses,
                    "Esperava ) depois dos argumentos. Separe os argumentos com ;",
                )?;
                Ok(Comando {
                    tipo: TipoComando::Chamada { nome, argumentos },
                    posicao,
                })
            }

            TipoToken::Igual => Err(self.erro_aqui(&format!(
                "Para guardar um valor, use <- em vez de =. Exemplo: {nome} <- 10. \
                 Na Rubra, = serve para comparar."
            ))),

            TipoToken::Identificador(_) if matches!(nome.as_str(), "int" | "float" | "string" | "bool") => {
                let sugestao = match nome.as_str() {
                    "int" => "inteiro",
                    "float" => "real",
                    "string" => "texto",
                    _ => "logico",
                };
                Err(Diagnostico::novo(
                    posicao.linha,
                    posicao.coluna,
                    format!("Na Rubra, o tipo {nome} se escreve {sugestao}."),
                ))
            }

            TipoToken::NovaLinha | TipoToken::Fim | TipoToken::FechaChave => Err(Diagnostico::novo(
                posicao.linha,
                posicao.coluna,
                format!(
                    "O nome {nome} sozinho não faz nada. Para mostrar o valor, use mostre {nome}. \
                     Para guardar um valor, use {nome} <- ..."
                ),
            )),

            _ => Err(self.erro_esperado(&format!(
                "Depois de {nome}, esperava <- (para guardar um valor) ou ( (para chamar uma rotina)."
            ))),
        }
    }

    fn fim_da_instrucao_a_seguir(&mut self) -> bool {
        matches!(
            self.tipo_atual(),
            TipoToken::NovaLinha | TipoToken::Fim | TipoToken::FechaChave
        )
    }

    // ==================================================================
    // BLOCOS
    // ==================================================================

    /// `{ comandos }`. A chave pode estar na mesma linha ou na linha seguinte.
    fn bloco(&mut self, dono: &str) -> Resultado<Vec<Comando>> {
        self.pular_quebras();
        if !self.verificar(&TipoToken::AbreChave) {
            return Err(self.erro_esperado(&format!("Esperava {{ para abrir o bloco de {dono}.")));
        }
        let abertura = self.avancar_posicao();
        self.blocos += 1;

        let mut comandos = Vec::new();
        loop {
            self.pular_quebras();
            match self.tipo_atual() {
                TipoToken::FechaChave => break,
                TipoToken::Fim => {
                    return Err(Diagnostico::novo(
                        abertura.linha,
                        abertura.coluna,
                        format!(
                            "O bloco de {dono} aberto aqui não foi fechado. Coloque }} no final do bloco."
                        ),
                    ));
                }
                _ => {}
            }
            comandos.push(self.comando()?);
            self.esperar_fim_da_instrucao()?;
        }

        self.avancar(); // }
        self.blocos -= 1;
        Ok(comandos)
    }

    /// Tipo do próximo token que não seja quebra de linha, sem consumir nada.
    fn proximo_apos_quebras(&mut self) -> TipoToken {
        let salvo = self.posicao;
        self.pular_quebras();
        let tipo = self.tipo_atual().clone();
        self.posicao = salvo;
        tipo
    }

    fn condicao(&mut self, depois_de: &str) -> Resultado<Expressao> {
        if self.fim_da_instrucao_a_seguir() || self.verificar(&TipoToken::AbreChave) {
            return Err(self.erro_esperado(&format!("Depois de {depois_de}, escreva a condição.")));
        }
        self.expressao()
    }

    fn esperar_palavra(&mut self, palavra: PalavraChave, mensagem: &str) -> Resultado<Posicao> {
        match self.corresponder_palavra(palavra) {
            Some(p) => Ok(p),
            None => Err(self.erro_esperado(mensagem)),
        }
    }

    /// Nome (identificador) com mensagem própria para palavras reservadas.
    fn nome(&mut self, mensagem: &str) -> Resultado<String> {
        match self.tipo_atual().clone() {
            TipoToken::Identificador(nome) => {
                self.avancar();
                Ok(nome)
            }
            TipoToken::Palavra(p) => Err(self.erro_aqui(&format!(
                "{} é uma palavra reservada da Rubra e não pode ser usada como nome.",
                p.como_texto()
            ))),
            _ => Err(self.erro_esperado(mensagem)),
        }
    }

    // ==================================================================
    // CONDIÇÕES
    // ==================================================================

    fn se(&mut self, posicao: Posicao) -> Resultado<Comando> {
        self.avancar(); // se
        let condicao = self.condicao("se")?;
        let corpo = self.bloco("se")?;
        let mut casos = Vec::new();

        while self.proximo_apos_quebras() == TipoToken::Palavra(PalavraChave::Caso) {
            self.pular_quebras();
            self.avancar(); // caso
            if self.corresponder_palavra(PalavraChave::Contrario).is_some() {
                let corpo = self.bloco("caso contrario")?;
                casos.push(Caso {
                    condicao: None,
                    corpo,
                });
                if self.proximo_apos_quebras() == TipoToken::Palavra(PalavraChave::Caso) {
                    self.pular_quebras();
                    return Err(self.erro_aqui(
                        "caso contrario deve ser a última alternativa. Coloque os outros caso antes dele.",
                    ));
                }
                break;
            }
            let condicao = self.condicao("caso")?;
            let corpo = self.bloco("caso")?;
            casos.push(Caso {
                condicao: Some(condicao),
                corpo,
            });
        }

        Ok(Comando {
            tipo: TipoComando::Se {
                condicao,
                corpo,
                casos,
            },
            posicao,
        })
    }

    // ==================================================================
    // LAÇOS
    // ==================================================================

    fn contando(&mut self, posicao: Posicao) -> Resultado<Comando> {
        self.avancar(); // contando
        let variavel = self.nome(
            "Depois de contando, escreva o nome do contador. Exemplo: contando i de 1 ate 10",
        )?;
        self.esperar_palavra(
            PalavraChave::De,
            &format!("Esperava de depois do contador. Exemplo: contando {variavel} de 1 ate 10"),
        )?;
        let inicio = self.expressao()?;
        self.esperar_palavra(
            PalavraChave::Ate,
            &format!(
                "Esperava ate depois do valor inicial. Exemplo: contando {variavel} de 1 ate 10"
            ),
        )?;
        let fim = self.expressao()?;
        let decrescente = self
            .corresponder_palavra(PalavraChave::Decrescendo)
            .is_some();
        let corpo = self.bloco("contando")?;
        Ok(Comando {
            tipo: TipoComando::Contando {
                variavel,
                inicio,
                fim,
                decrescente,
                corpo,
            },
            posicao,
        })
    }

    fn enquanto(&mut self, posicao: Posicao) -> Resultado<Comando> {
        self.avancar(); // enquanto
        let condicao = self.condicao("enquanto")?;
        let corpo = self.bloco("enquanto")?;
        Ok(Comando {
            tipo: TipoComando::Enquanto { condicao, corpo },
            posicao,
        })
    }

    fn repita(&mut self, posicao: Posicao) -> Resultado<Comando> {
        self.avancar(); // repita
        let corpo = self.bloco("repita")?;
        if self.proximo_apos_quebras() == TipoToken::Palavra(PalavraChave::Ate) {
            self.pular_quebras();
        }
        self.esperar_palavra(
            PalavraChave::Ate,
            "Depois do bloco de repita, escreva ate que e a condição: } ate que condicao",
        )?;
        self.esperar_palavra(
            PalavraChave::Que,
            "Esperava que depois de ate: } ate que condicao",
        )?;
        let condicao = self.condicao("ate que")?;
        Ok(Comando {
            tipo: TipoComando::Repita { corpo, condicao },
            posicao,
        })
    }

    fn para_cada(&mut self, posicao: Posicao) -> Resultado<Comando> {
        self.avancar(); // para
        if self.corresponder_palavra(PalavraChave::Cada).is_none() {
            if let TipoToken::Identificador(nome) = self.tipo_atual().clone() {
                return Err(self.erro_aqui(&format!(
                    "Para contar, a Rubra usa contando: contando {nome} de 1 ate 10. \
                     Para percorrer uma lista, use para cada item em lista."
                )));
            }
            return Err(self.erro_esperado("Esperava cada depois de para: para cada item em lista"));
        }
        let variavel = self.nome(
            "Depois de para cada, escreva o nome da variável. Exemplo: para cada aluno em alunos",
        )?;
        self.esperar_palavra(
            PalavraChave::Em,
            &format!("Esperava em depois da variável. Exemplo: para cada {variavel} em lista"),
        )?;
        let origem = self.expressao()?;
        let corpo = self.bloco("para cada")?;
        Ok(Comando {
            tipo: TipoComando::ParaCada {
                variavel,
                origem,
                corpo,
            },
            posicao,
        })
    }

    // ==================================================================
    // LISTAS
    // ==================================================================

    /// `adicione valor em lista`
    fn adicione(&mut self, posicao: Posicao) -> Resultado<Comando> {
        self.avancar(); // adicione
        let valor = self.expressao()?;
        self.esperar_palavra(
            PalavraChave::Em,
            "Esperava em depois do valor. Exemplo: adicione 40 em numeros",
        )?;
        let lista = self.nome("Esperava o nome da lista depois de em.")?;
        if self.verificar(&TipoToken::AbreColchete) {
            let valor = if matches!(
                valor.tipo,
                TipoExpressao::Binaria { .. } | TipoExpressao::Unaria { .. }
            ) {
                "valor".to_string()
            } else {
                valor.to_string()
            };
            return Err(self.erro_aqui(&format!(
                "Para colocar um valor em uma posição, use insira: \
                 insira {valor} na posicao 2 de {lista}. O adicione coloca sempre no final."
            )));
        }
        Ok(Comando {
            tipo: TipoComando::Adicione { valor, lista },
            posicao,
        })
    }

    /// `insira valor na posicao N de lista`
    fn insira(&mut self, posicao: Posicao) -> Resultado<Comando> {
        self.avancar(); // insira
        let valor = self.expressao()?;
        let exemplo = "Exemplo: insira 15 na posicao 2 de numeros";
        if !matches!(self.tipo_atual(), TipoToken::Identificador(n) if n == "na") {
            return Err(
                self.erro_esperado(&format!("Esperava na posicao depois do valor. {exemplo}"))
            );
        }
        self.avancar(); // na
        self.esperar_palavra(
            PalavraChave::Posicao,
            &format!("Esperava posicao depois de na. {exemplo}"),
        )?;
        let indice = self.expressao()?;
        self.esperar_palavra(
            PalavraChave::De,
            &format!("Esperava de depois da posição. {exemplo}"),
        )?;
        let lista = self.nome(&format!("Esperava o nome da lista depois de de. {exemplo}"))?;
        Ok(Comando {
            tipo: TipoComando::Insira {
                valor,
                posicao: indice,
                lista,
            },
            posicao,
        })
    }

    /// `remova lista[N]`
    fn remova(&mut self, posicao: Posicao) -> Resultado<Comando> {
        self.avancar(); // remova
        let lista =
            self.nome("Esperava o nome da lista depois de remova. Exemplo: remova numeros[2]")?;
        if !self.verificar(&TipoToken::AbreColchete) {
            return Err(self.erro_esperado(&format!(
                "Informe a posição que será removida: remova {lista}[2]"
            )));
        }
        self.avancar();
        self.abrir();
        let indice = self.expressao()?;
        self.fechar(&TipoToken::FechaColchete, "Esperava ] depois da posição.")?;
        Ok(Comando {
            tipo: TipoComando::Remova { lista, indice },
            posicao,
        })
    }

    // ==================================================================
    // ROTINAS E FUNÇÕES
    // ==================================================================

    fn subprograma(&mut self, posicao: Posicao, eh_funcao: bool) -> Resultado<Comando> {
        let categoria = if eh_funcao { "funcao" } else { "rotina" };
        if self.blocos > 0 || self.subprograma.is_some() {
            return Err(self.erro_aqui(&format!(
                "Uma {categoria} deve ser declarada fora de outros blocos, no nível principal do programa."
            )));
        }
        self.avancar(); // rotina | funcao

        let nome = self.nome(&format!(
            "Esperava o nome da {categoria} depois de {categoria}."
        ))?;
        if nome == "tamanho" {
            return Err(Diagnostico::novo(
                posicao.linha,
                posicao.coluna,
                format!(
                    "O nome tamanho pertence a uma função nativa da Rubra e não pode ser usado para declarar uma {categoria}."
                ),
            ));
        }

        let parametros = if self.corresponder_palavra(PalavraChave::Requer).is_some() {
            self.parametros(&nome)?
        } else if self.verificar(&TipoToken::AbreParenteses) {
            return Err(self.erro_aqui(&format!(
                "Os parâmetros vêm depois de requer: {categoria} {nome} requer (inteiro a; inteiro b). \
                 Sem parâmetros, escreva apenas {categoria} {nome}."
            )));
        } else {
            Vec::new()
        };

        let retorno = if eh_funcao {
            self.esperar_palavra(
                PalavraChave::Resulta,
                &format!("Toda função precisa dizer o tipo do resultado. Exemplo: funcao {nome} resulta em inteiro {{"),
            )?;
            self.esperar_palavra(
                PalavraChave::Em,
                "Esperava em depois de resulta: resulta em inteiro",
            )?;
            Some(self.tipo_retorno()?)
        } else {
            if self.verificar(&TipoToken::Palavra(PalavraChave::Resulta)) {
                return Err(self.erro_aqui(&format!(
                    "Uma rotina não devolve valor. Se {nome} deve produzir um resultado, declare-a como funcao."
                )));
            }
            None
        };

        self.subprograma = Some((nome.clone(), eh_funcao));
        let corpo = self.bloco(&format!("{categoria} {nome}"));
        self.subprograma = None;
        let corpo = corpo?;

        Ok(Comando {
            tipo: TipoComando::Subprograma(Rc::new(Subprograma {
                nome,
                parametros,
                retorno,
                corpo,
                posicao,
            })),
            posicao,
        })
    }

    fn tipo_retorno(&mut self) -> Resultado<TipoRetorno> {
        if self.corresponder_palavra(PalavraChave::Lista).is_some() {
            return match self.tipo_dado() {
                Some(t) => Ok(TipoRetorno::Lista(t)),
                None => Err(self.erro_esperado(
                    "Esperava o tipo dos itens depois de lista. Exemplo: resulta em lista inteiro",
                )),
            };
        }
        match self.tipo_dado() {
            Some(t) => Ok(TipoRetorno::Escalar(t)),
            None => Err(self.erro_esperado(
                "Esperava o tipo do resultado depois de resulta em: inteiro, real, texto, logico ou lista.",
            )),
        }
    }

    /// `(inteiro a; real b; lista itens; altera inteiro x; altera lista v)`
    fn parametros(&mut self, nome_subprograma: &str) -> Resultado<Vec<Parametro>> {
        if !self.verificar(&TipoToken::AbreParenteses) {
            return Err(self.erro_esperado(
                "Esperava ( depois de requer. Exemplo: requer (inteiro a; inteiro b)",
            ));
        }
        self.avancar();
        self.abrir();

        let mut parametros = Vec::new();
        let mut nomes = HashSet::new();

        if self.verificar(&TipoToken::FechaParenteses) {
            return Err(self.erro_aqui(&format!(
                "A lista de parâmetros está vazia. Sem parâmetros, não use requer: escreva apenas o nome {nome_subprograma}."
            )));
        }

        loop {
            let inicio = self.atual().clone();
            let posicao = Posicao {
                linha: inicio.linha,
                coluna: inicio.coluna,
            };
            let altera = self.corresponder_palavra(PalavraChave::Altera).is_some();

            let tipo = if self.corresponder_palavra(PalavraChave::Lista).is_some() {
                if self.tipo_dado().is_some() {
                    return Err(Diagnostico::novo(
                        posicao.linha,
                        posicao.coluna,
                        "Em parâmetros, escreva apenas \"lista\" e o nome. Exemplo: lista alunos. \
                         O tipo dos itens vem da lista usada na chamada.",
                    ));
                }
                TipoParametro::Lista
            } else if let Some(t) = self.tipo_dado() {
                TipoParametro::Escalar(t)
            } else {
                return Err(self.erro_esperado(
                    "Esperava o tipo do parâmetro (inteiro, real, texto, logico) ou a palavra lista.",
                ));
            };

            let nome = self.nome("Esperava o nome do parâmetro.")?;
            if !nomes.insert(nome.clone()) {
                return Err(Diagnostico::novo(
                    posicao.linha,
                    posicao.coluna,
                    format!("O parâmetro {nome} aparece mais de uma vez em {nome_subprograma}."),
                ));
            }
            parametros.push(Parametro {
                nome,
                tipo,
                altera,
                posicao,
            });

            if self.verificar(&TipoToken::PontoEVirgula) {
                self.avancar();
                continue;
            }
            break;
        }

        self.fechar(
            &TipoToken::FechaParenteses,
            "Esperava ) depois dos parâmetros. Separe os parâmetros com ;",
        )?;
        Ok(parametros)
    }

    fn devolva(&mut self, posicao: Posicao) -> Resultado<Comando> {
        let Some((nome, eh_funcao)) = self.subprograma.clone() else {
            return Err(self.erro_aqui("devolva só pode ser usado dentro de uma função ou rotina."));
        };
        self.avancar(); // devolva

        let tem_valor = !self.fim_da_instrucao_a_seguir();
        match (eh_funcao, tem_valor) {
            (true, false) => Err(Diagnostico::novo(
                posicao.linha,
                posicao.coluna,
                format!("A função {nome} precisa devolver um valor. Exemplo: devolva resultado"),
            )),
            (false, true) => Err(self.erro_aqui(&format!(
                "A rotina {nome} não devolve valor. Use devolva sozinho para sair da rotina, \
                 ou declare {nome} como funcao."
            ))),
            (true, true) => Ok(Comando {
                tipo: TipoComando::Devolva(Some(self.expressao()?)),
                posicao,
            }),
            (false, false) => Ok(Comando {
                tipo: TipoComando::Devolva(None),
                posicao,
            }),
        }
    }

    // ==================================================================
    // EXPRESSÕES
    // ==================================================================

    pub fn expressao(&mut self) -> Resultado<Expressao> {
        self.ou()
    }

    fn ou(&mut self) -> Resultado<Expressao> {
        let mut esquerda = self.e()?;
        while let Some(pos) = self.corresponder_palavra(PalavraChave::Ou) {
            let direita = self.e()?;
            esquerda = binaria(esquerda, OperadorBinario::Ou, direita, pos);
        }
        Ok(esquerda)
    }

    fn e(&mut self) -> Resultado<Expressao> {
        let mut esquerda = self.nao()?;
        while let Some(pos) = self.corresponder_palavra(PalavraChave::E) {
            let direita = self.nao()?;
            esquerda = binaria(esquerda, OperadorBinario::E, direita, pos);
        }
        Ok(esquerda)
    }

    fn nao(&mut self) -> Resultado<Expressao> {
        if let Some(pos) = self.corresponder_palavra(PalavraChave::Nao) {
            let valor = self.nao()?;
            return Ok(unaria(OperadorUnario::Nao, valor, pos));
        }
        self.igualdade()
    }

    fn igualdade(&mut self) -> Resultado<Expressao> {
        let esquerda = self.comparacao()?;
        let Some((operador, pos)) = self.operador_igualdade() else {
            return Ok(esquerda);
        };
        let direita = self.comparacao()?;

        if let Some((repetido, pos2)) = self.operador_igualdade() {
            return Err(Diagnostico::novo(
                pos2.linha,
                pos2.coluna,
                format!(
                    "Não é possível encadear \"{}\" e \"{}\" na mesma comparação. \
                     Use e para juntar duas comparações, por exemplo: a = b e b = c",
                    operador.simbolo(),
                    repetido.simbolo()
                ),
            ));
        }
        Ok(binaria(esquerda, operador, direita, pos))
    }

    fn operador_igualdade(&mut self) -> Option<(OperadorBinario, Posicao)> {
        let operador = match self.tipo_atual() {
            TipoToken::Igual => OperadorBinario::Igual,
            TipoToken::Diferente => OperadorBinario::Diferente,
            _ => return None,
        };
        Some((operador, self.avancar_posicao()))
    }

    fn comparacao(&mut self) -> Resultado<Expressao> {
        let esquerda = self.soma()?;
        let Some((operador, pos)) = self.operador_comparacao() else {
            return Ok(esquerda);
        };
        let direita = self.soma()?;

        if let Some((repetido, pos2)) = self.operador_comparacao() {
            return Err(Diagnostico::novo(
                pos2.linha,
                pos2.coluna,
                format!(
                    "Não é possível encadear comparações como a {} b {} c. \
                     Use e para juntar duas comparações, por exemplo: 1 < x e x < 5",
                    operador.simbolo(),
                    repetido.simbolo()
                ),
            ));
        }
        Ok(binaria(esquerda, operador, direita, pos))
    }

    fn operador_comparacao(&mut self) -> Option<(OperadorBinario, Posicao)> {
        let operador = match self.tipo_atual() {
            TipoToken::Maior => OperadorBinario::Maior,
            TipoToken::Menor => OperadorBinario::Menor,
            TipoToken::MaiorIgual => OperadorBinario::MaiorIgual,
            TipoToken::MenorIgual => OperadorBinario::MenorIgual,
            _ => return None,
        };
        Some((operador, self.avancar_posicao()))
    }

    fn soma(&mut self) -> Resultado<Expressao> {
        let mut esquerda = self.produto()?;
        loop {
            let operador = match self.tipo_atual() {
                TipoToken::Mais => OperadorBinario::Soma,
                TipoToken::Menos => OperadorBinario::Subtracao,
                _ => break,
            };
            let pos = self.avancar_posicao();
            let direita = self.produto()?;
            esquerda = binaria(esquerda, operador, direita, pos);
        }
        Ok(esquerda)
    }

    fn produto(&mut self) -> Resultado<Expressao> {
        let mut esquerda = self.unario()?;
        loop {
            let operador = match self.tipo_atual() {
                TipoToken::Vezes => OperadorBinario::Multiplicacao,
                TipoToken::Barra => OperadorBinario::Divisao,
                TipoToken::Resto => OperadorBinario::Resto,
                TipoToken::Palavra(PalavraChave::Div) => OperadorBinario::DivisaoInteira,
                _ => break,
            };
            let pos = self.avancar_posicao();
            let direita = self.unario()?;
            esquerda = binaria(esquerda, operador, direita, pos);
        }
        Ok(esquerda)
    }

    fn unario(&mut self) -> Resultado<Expressao> {
        if self.verificar(&TipoToken::Menos) {
            let pos = self.avancar_posicao();
            let valor = self.unario()?;
            return Ok(unaria(OperadorUnario::Negativo, valor, pos));
        }
        if self.verificar(&TipoToken::Palavra(PalavraChave::Nao)) {
            return Err(self.erro_aqui(
                "Aqui o nao precisa de parênteses, porque ele vale para a comparação inteira. \
                 Exemplo: 1 + (nao a) ou a = (nao b)",
            ));
        }
        self.primario()
    }

    fn primario(&mut self) -> Resultado<Expressao> {
        let token = self.atual().clone();
        let pos = Posicao {
            linha: token.linha,
            coluna: token.coluna,
        };

        let tipo = match token.tipo {
            TipoToken::NumeroInteiro(n) => {
                self.avancar();
                TipoExpressao::Inteiro(n)
            }
            TipoToken::NumeroReal(r) => {
                self.avancar();
                TipoExpressao::Real(r)
            }
            TipoToken::Texto(partes) => {
                self.avancar();
                TipoExpressao::Texto(partes)
            }
            TipoToken::Palavra(PalavraChave::Verdadeiro) => {
                self.avancar();
                TipoExpressao::Logico(true)
            }
            TipoToken::Palavra(PalavraChave::Falso) => {
                self.avancar();
                TipoExpressao::Logico(false)
            }
            TipoToken::Palavra(PalavraChave::Pergunte) => {
                self.avancar();
                match self.tipo_atual().clone() {
                    TipoToken::Texto(partes) => {
                        self.avancar();
                        TipoExpressao::Pergunte(partes)
                    }
                    _ => {
                        return Err(self.erro_esperado(
                            "Depois de pergunte, escreva a mensagem entre aspas. Exemplo: pergunte \"Qual é o seu nome?\"",
                        ));
                    }
                }
            }
            TipoToken::AbreColchete => {
                self.avancar();
                self.abrir();
                let itens = self.lista_de_expressoes(&TipoToken::FechaColchete)?;
                self.fechar(
                    &TipoToken::FechaColchete,
                    "Esperava ] para fechar a lista. Separe os itens com ;",
                )?;
                TipoExpressao::Lista(itens)
            }
            TipoToken::AbreParenteses => {
                self.avancar();
                self.abrir();
                let dentro = self.expressao()?;
                self.fechar(
                    &TipoToken::FechaParenteses,
                    "Esperava ) para fechar o parêntese.",
                )?;
                // Os parênteses só servem para agrupar; a árvore já registra a ordem.
                return Ok(dentro);
            }
            TipoToken::Identificador(nome) => {
                self.avancar();
                if self.verificar(&TipoToken::AbreParenteses) {
                    self.avancar();
                    self.abrir();
                    let argumentos = self.lista_de_expressoes(&TipoToken::FechaParenteses)?;
                    self.fechar(
                        &TipoToken::FechaParenteses,
                        "Esperava ) depois dos argumentos. Separe os argumentos com ;",
                    )?;
                    TipoExpressao::Chamada { nome, argumentos }
                } else if self.verificar(&TipoToken::AbreColchete) {
                    let pos_colchete = self.avancar_posicao();
                    self.abrir();
                    let indice = self.expressao()?;
                    self.fechar(
                        &TipoToken::FechaColchete,
                        "Esperava ] depois do índice da lista.",
                    )?;
                    return Ok(Expressao {
                        tipo: TipoExpressao::AcessoLista {
                            nome,
                            indice: Box::new(indice),
                        },
                        posicao: pos_colchete,
                    });
                } else {
                    TipoExpressao::Variavel(nome)
                }
            }
            _ => return Err(self.erro_esperado("Esperava um valor ou uma expressão.")),
        };

        Ok(Expressao { tipo, posicao: pos })
    }

    /// Lê `a; b; c` até (sem consumir) o fechamento. Aceita lista vazia.
    fn lista_de_expressoes(&mut self, fechamento: &TipoToken) -> Resultado<Vec<Expressao>> {
        let mut itens = Vec::new();
        if self.verificar(fechamento) {
            return Ok(itens);
        }
        loop {
            itens.push(self.expressao()?);
            if self.verificar(&TipoToken::PontoEVirgula) {
                self.avancar();
                continue;
            }
            break;
        }
        Ok(itens)
    }

    // ==================================================================
    // FIM DE INSTRUÇÃO
    // ==================================================================

    /// Uma instrução termina na quebra de linha, no fim do arquivo ou antes de `}`.
    pub fn esperar_fim_da_instrucao(&mut self) -> Resultado<()> {
        match self.tipo_atual() {
            TipoToken::NovaLinha => {
                self.avancar();
                Ok(())
            }
            TipoToken::Fim | TipoToken::FechaChave => Ok(()),
            _ => Err(self.erro_esperado(
                "Esperava o fim da instrução. Cada instrução deve ficar em sua própria linha.",
            )),
        }
    }

    pub fn pular_quebras(&mut self) {
        while self.verificar(&TipoToken::NovaLinha) {
            self.avancar();
        }
    }

    // ==================================================================
    // NAVEGAÇÃO
    // ==================================================================

    fn abrir(&mut self) {
        self.aninhamento += 1;
    }

    fn fechar(&mut self, tipo: &TipoToken, mensagem: &str) -> Resultado<()> {
        if !self.verificar(tipo) {
            return Err(self.erro_esperado(mensagem));
        }
        self.aninhamento -= 1;
        self.avancar();
        Ok(())
    }

    /// Token atual. Dentro de `( )` e `[ ]`, quebras de linha são puladas.
    fn atual(&mut self) -> &Token {
        if self.aninhamento > 0 {
            while self.tokens[self.posicao].tipo == TipoToken::NovaLinha {
                self.posicao += 1;
            }
        }
        &self.tokens[self.posicao]
    }

    fn tipo_atual(&mut self) -> &TipoToken {
        &self.atual().tipo
    }

    fn verificar(&mut self, tipo: &TipoToken) -> bool {
        self.tipo_atual() == tipo
    }

    fn avancar(&mut self) -> Token {
        let token = self.atual().clone();
        if token.tipo != TipoToken::Fim {
            self.posicao += 1;
        }
        token
    }

    fn avancar_posicao(&mut self) -> Posicao {
        let t = self.avancar();
        Posicao {
            linha: t.linha,
            coluna: t.coluna,
        }
    }

    fn corresponder_palavra(&mut self, palavra: PalavraChave) -> Option<Posicao> {
        if self.verificar(&TipoToken::Palavra(palavra)) {
            Some(self.avancar_posicao())
        } else {
            None
        }
    }

    // ==================================================================
    // ERROS
    // ==================================================================

    fn erro_aqui(&mut self, mensagem: &str) -> Diagnostico {
        let t = self.atual();
        Diagnostico::novo(t.linha, t.coluna, mensagem)
    }

    /// Erro "esperava X", com o token encontrado e dicas para enganos comuns.
    fn erro_esperado(&mut self, mensagem: &str) -> Diagnostico {
        let t = self.atual().clone();
        let mut texto = format!("{mensagem}\n\nEncontrei {}.", t.tipo.descrever());

        if t.tipo == TipoToken::Atribuicao {
            texto.push_str(
                "\n\nDica: <- é atribuição. Se você quis comparar com um número negativo, \
                 separe com espaço: x < -1",
            );
        }

        Diagnostico::novo(t.linha, t.coluna, texto)
    }
}

fn binaria(
    esquerda: Expressao,
    operador: OperadorBinario,
    direita: Expressao,
    posicao: Posicao,
) -> Expressao {
    Expressao {
        tipo: TipoExpressao::Binaria {
            esquerda: Box::new(esquerda),
            operador,
            direita: Box::new(direita),
        },
        posicao,
    }
}

fn unaria(operador: OperadorUnario, valor: Expressao, posicao: Posicao) -> Expressao {
    Expressao {
        tipo: TipoExpressao::Unaria {
            operador,
            valor: Box::new(valor),
        },
        posicao,
    }
}
