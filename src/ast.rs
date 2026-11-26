//! Árvore sintática (AST) da Rubra.

use std::fmt;
use std::rc::Rc;

use crate::token::ParteTexto;

// ======================================================================
// PROGRAMA E COMANDOS
// ======================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Programa {
    pub comandos: Vec<Comando>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoDado {
    Inteiro,
    Real,
    Texto,
    Logico,
}

impl TipoDado {
    pub fn nome(self) -> &'static str {
        match self {
            TipoDado::Inteiro => "inteiro",
            TipoDado::Real => "real",
            TipoDado::Texto => "texto",
            TipoDado::Logico => "logico",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Comando {
    pub tipo: TipoComando,
    pub posicao: Posicao,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TipoComando {
    /// `inteiro idade <- 16` ou `inteiro idade`
    DeclaracaoVariavel {
        tipo_dado: TipoDado,
        nome: String,
        valor: Option<Expressao>,
    },
    /// `lista inteiro numeros <- [10; 20]` ou `lista inteiro numeros`
    DeclaracaoLista {
        tipo_elemento: TipoDado,
        nome: String,
        valor: Option<Expressao>,
    },
    /// `idade <- 17`
    Atribuicao { nome: String, valor: Expressao },
    /// `numeros[2] <- 99`
    AtribuicaoLista {
        nome: String,
        indice: Expressao,
        valor: Expressao,
    },
    /// `mostre valor`
    Mostre(Expressao),
    /// `mostrarAluno("Ana"; 16)` usado como instrução
    Chamada {
        nome: String,
        argumentos: Vec<Expressao>,
    },
    /// `se ... { } caso ... { } caso contrario { }`
    Se {
        condicao: Expressao,
        corpo: Vec<Comando>,
        casos: Vec<Caso>,
    },
    /// `contando i de 1 ate 10 { }` e `contando i de 10 ate 1 decrescendo { }`
    Contando {
        variavel: String,
        inicio: Expressao,
        fim: Expressao,
        decrescente: bool,
        corpo: Vec<Comando>,
    },
    /// `enquanto condicao { }`
    Enquanto {
        condicao: Expressao,
        corpo: Vec<Comando>,
    },
    /// `repita { } ate que condicao`
    Repita {
        corpo: Vec<Comando>,
        condicao: Expressao,
    },
    /// `para cada item em lista { }`
    ParaCada {
        variavel: String,
        origem: Expressao,
        corpo: Vec<Comando>,
    },
    /// `adicione valor em lista` (no final)
    Adicione { valor: Expressao, lista: String },
    /// `insira valor na posicao 2 de lista`
    Insira {
        valor: Expressao,
        posicao: Expressao,
        lista: String,
    },
    /// `remova lista[2]`
    Remova { lista: String, indice: Expressao },
    /// `rotina ... { }` ou `funcao ... { }`
    Subprograma(Rc<Subprograma>),
    /// `devolva valor` (função) ou `devolva` (rotina)
    Devolva(Option<Expressao>),
}

/// Uma alternativa de `se`: `caso condicao { }` ou `caso contrario { }` (condição `None`).
#[derive(Debug, Clone, PartialEq)]
pub struct Caso {
    pub condicao: Option<Expressao>,
    pub corpo: Vec<Comando>,
}

/// Rotina (sem retorno) ou função (com `resulta em`).
#[derive(Debug, Clone, PartialEq)]
pub struct Subprograma {
    pub nome: String,
    pub parametros: Vec<Parametro>,
    /// `None` para rotinas.
    pub retorno: Option<TipoRetorno>,
    pub corpo: Vec<Comando>,
    pub posicao: Posicao,
}

impl Subprograma {
    pub fn eh_funcao(&self) -> bool {
        self.retorno.is_some()
    }

    pub fn categoria(&self) -> &'static str {
        if self.eh_funcao() {
            "função"
        } else {
            "rotina"
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parametro {
    pub nome: String,
    pub tipo: TipoParametro,
    /// `altera`: as mudanças feitas no parâmetro voltam para a variável usada na chamada.
    pub altera: bool,
    pub posicao: Posicao,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoParametro {
    Escalar(TipoDado),
    /// `lista nome`: o tipo dos itens vem da lista usada na chamada.
    Lista,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoRetorno {
    Escalar(TipoDado),
    Lista(TipoDado),
}

impl fmt::Display for TipoRetorno {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TipoRetorno::Escalar(t) => write!(f, "{}", t.nome()),
            TipoRetorno::Lista(t) => write!(f, "lista {}", t.nome()),
        }
    }
}

/// Forma compacta usada nos testes: uma instrução por linha.
impl fmt::Display for Programa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, comando) in self.comandos.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{comando}")?;
        }
        Ok(())
    }
}

fn escrever_bloco(f: &mut fmt::Formatter<'_>, corpo: &[Comando]) -> fmt::Result {
    write!(f, "{{")?;
    for (i, c) in corpo.iter().enumerate() {
        if i > 0 {
            write!(f, " ")?;
        }
        write!(f, "{c}")?;
    }
    write!(f, "}}")
}

impl fmt::Display for Comando {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.tipo {
            TipoComando::Se {
                condicao,
                corpo,
                casos,
            } => {
                write!(f, "(se {condicao} ")?;
                escrever_bloco(f, corpo)?;
                for caso in casos {
                    match &caso.condicao {
                        Some(c) => write!(f, " caso {c} ")?,
                        None => write!(f, " contrario ")?,
                    }
                    escrever_bloco(f, &caso.corpo)?;
                }
                write!(f, ")")
            }
            TipoComando::Contando {
                variavel,
                inicio,
                fim,
                decrescente,
                corpo,
            } => {
                let seta = if *decrescente { "desce" } else { "sobe" };
                write!(f, "(contando {variavel} {inicio} {seta} {fim} ")?;
                escrever_bloco(f, corpo)?;
                write!(f, ")")
            }
            TipoComando::Enquanto { condicao, corpo } => {
                write!(f, "(enquanto {condicao} ")?;
                escrever_bloco(f, corpo)?;
                write!(f, ")")
            }
            TipoComando::Repita { corpo, condicao } => {
                write!(f, "(repita ")?;
                escrever_bloco(f, corpo)?;
                write!(f, " ate {condicao})")
            }
            TipoComando::ParaCada {
                variavel,
                origem,
                corpo,
            } => {
                write!(f, "(para-cada {variavel} {origem} ")?;
                escrever_bloco(f, corpo)?;
                write!(f, ")")
            }
            TipoComando::Adicione { valor, lista } => write!(f, "(adicione {valor} {lista})"),
            TipoComando::Insira {
                valor,
                posicao,
                lista,
            } => write!(f, "(insira {valor} {lista}[{posicao}])"),
            TipoComando::Remova { lista, indice } => write!(f, "(remova {lista}[{indice}])"),
            TipoComando::Subprograma(s) => {
                write!(
                    f,
                    "({} {} (",
                    if s.eh_funcao() { "funcao" } else { "rotina" },
                    s.nome
                )?;
                for (i, p) in s.parametros.iter().enumerate() {
                    if i > 0 {
                        write!(f, "; ")?;
                    }
                    if p.altera {
                        write!(f, "altera ")?;
                    }
                    match p.tipo {
                        TipoParametro::Escalar(t) => write!(f, "{} {}", t.nome(), p.nome)?,
                        TipoParametro::Lista => write!(f, "lista {}", p.nome)?,
                    }
                }
                write!(f, ")")?;
                if let Some(r) = &s.retorno {
                    write!(f, " -> {r}")?;
                }
                write!(f, " ")?;
                escrever_bloco(f, &s.corpo)?;
                write!(f, ")")
            }
            TipoComando::Devolva(Some(v)) => write!(f, "(devolva {v})"),
            TipoComando::Devolva(None) => write!(f, "(devolva)"),
            TipoComando::DeclaracaoVariavel {
                tipo_dado,
                nome,
                valor,
            } => {
                write!(f, "(declara {} {nome}", tipo_dado.nome())?;
                if let Some(v) = valor {
                    write!(f, " {v}")?;
                }
                write!(f, ")")
            }
            TipoComando::DeclaracaoLista {
                tipo_elemento,
                nome,
                valor,
            } => {
                write!(f, "(declara lista {} {nome}", tipo_elemento.nome())?;
                if let Some(v) = valor {
                    write!(f, " {v}")?;
                }
                write!(f, ")")
            }
            TipoComando::Atribuicao { nome, valor } => write!(f, "(atribui {nome} {valor})"),
            TipoComando::AtribuicaoLista {
                nome,
                indice,
                valor,
            } => write!(f, "(atribui {nome}[{indice}] {valor})"),
            TipoComando::Mostre(valor) => write!(f, "(mostre {valor})"),
            TipoComando::Chamada { nome, argumentos } => {
                write!(f, "(chama {nome}")?;
                for arg in argumentos {
                    write!(f, " {arg}")?;
                }
                write!(f, ")")
            }
        }
    }
}

// ======================================================================
// EXPRESSÕES
// ======================================================================

/// Posição no código-fonte (linha e coluna começando em 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Posicao {
    pub linha: usize,
    pub coluna: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperadorBinario {
    Ou,
    E,
    Igual,
    Diferente,
    Maior,
    Menor,
    MaiorIgual,
    MenorIgual,
    Soma,
    Subtracao,
    Multiplicacao,
    Divisao,
    DivisaoInteira,
    Resto,
}

impl OperadorBinario {
    pub fn simbolo(self) -> &'static str {
        use OperadorBinario::*;
        match self {
            Ou => "ou",
            E => "e",
            Igual => "=",
            Diferente => "!=",
            Maior => ">",
            Menor => "<",
            MaiorIgual => ">=",
            MenorIgual => "<=",
            Soma => "+",
            Subtracao => "-",
            Multiplicacao => "*",
            Divisao => "/",
            DivisaoInteira => "div",
            Resto => "%",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperadorUnario {
    /// `-x`
    Negativo,
    /// `nao x`
    Nao,
}

impl OperadorUnario {
    pub fn simbolo(self) -> &'static str {
        match self {
            OperadorUnario::Negativo => "-",
            OperadorUnario::Nao => "nao",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expressao {
    pub tipo: TipoExpressao,
    pub posicao: Posicao,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TipoExpressao {
    Inteiro(i64),
    Real(f64),
    /// Texto entre aspas, já dividido em trechos literais e variáveis interpoladas.
    Texto(Vec<ParteTexto>),
    Logico(bool),
    Variavel(String),
    /// `[a; b; c]`
    Lista(Vec<Expressao>),
    /// `nome[indice]`
    AcessoLista {
        nome: String,
        indice: Box<Expressao>,
    },
    Binaria {
        esquerda: Box<Expressao>,
        operador: OperadorBinario,
        direita: Box<Expressao>,
    },
    Unaria {
        operador: OperadorUnario,
        valor: Box<Expressao>,
    },
    /// `pergunte "mensagem"`
    Pergunte(Vec<ParteTexto>),
    /// `nome(arg1; arg2)`
    Chamada {
        nome: String,
        argumentos: Vec<Expressao>,
    },
}

/// Forma compacta e sem ambiguidade, usada nos testes e no `--arvore`:
/// `10 + 2 * 3` vira `(+ 10 (* 2 3))`.
impl fmt::Display for Expressao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.tipo {
            TipoExpressao::Inteiro(n) => write!(f, "{n}"),
            TipoExpressao::Real(r) => write!(f, "{}", formatar_real(*r)),
            TipoExpressao::Texto(partes) => escrever_texto(f, partes),
            TipoExpressao::Logico(true) => write!(f, "verdadeiro"),
            TipoExpressao::Logico(false) => write!(f, "falso"),
            TipoExpressao::Variavel(nome) => write!(f, "{nome}"),
            TipoExpressao::Lista(itens) => {
                write!(f, "[")?;
                for (i, item) in itens.iter().enumerate() {
                    if i > 0 {
                        write!(f, "; ")?;
                    }
                    write!(f, "{item}")?;
                }
                write!(f, "]")
            }
            TipoExpressao::AcessoLista { nome, indice } => write!(f, "{nome}[{indice}]"),
            TipoExpressao::Binaria {
                esquerda,
                operador,
                direita,
            } => write!(f, "({} {esquerda} {direita})", operador.simbolo()),
            TipoExpressao::Unaria { operador, valor } => {
                write!(f, "({} {valor})", operador.simbolo())
            }
            TipoExpressao::Pergunte(partes) => {
                write!(f, "(pergunte ")?;
                escrever_texto(f, partes)?;
                write!(f, ")")
            }
            TipoExpressao::Chamada { nome, argumentos } => {
                write!(f, "{nome}(")?;
                for (i, arg) in argumentos.iter().enumerate() {
                    if i > 0 {
                        write!(f, "; ")?;
                    }
                    write!(f, "{arg}")?;
                }
                write!(f, ")")
            }
        }
    }
}

fn escrever_texto(f: &mut fmt::Formatter<'_>, partes: &[ParteTexto]) -> fmt::Result {
    write!(f, "\"")?;
    for parte in partes {
        match parte {
            ParteTexto::Literal(s) => write!(f, "{}", s.replace('{', "{{").replace('}', "}}"))?,
            ParteTexto::Variavel { nome, .. } => write!(f, "{{{nome}}}")?,
        }
    }
    write!(f, "\"")
}

/// Real no formato brasileiro, para exibir a árvore: 8.5 → "8,5" e 5.0 → "5,0"
/// (o ",0" mostra que o literal é real). A saída do `mostre` terá formatação própria.
fn formatar_real(valor: f64) -> String {
    let texto = if valor.fract() == 0.0 && valor.is_finite() {
        format!("{valor:.1}")
    } else {
        format!("{valor}")
    };
    texto.replace('.', ",")
}
