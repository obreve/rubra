//! Tokens da Rubra.

/// Uma parte de um texto entre aspas: trecho literal ou variável interpolada (`{nome}`).
#[derive(Debug, Clone, PartialEq)]
pub enum ParteTexto {
    Literal(String),
    Variavel {
        nome: String,
        linha: usize,
        coluna: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PalavraChave {
    // Tipos
    Inteiro,
    Real,
    Texto,
    Logico,
    Lista,
    // Valores lógicos
    Verdadeiro,
    Falso,
    // Entrada e saída
    Mostre,
    Pergunte,
    // Condições
    Se,
    Caso,
    Contrario,
    // Laços
    Contando,
    De,
    Ate,
    Decrescendo,
    Enquanto,
    Repita,
    Que,
    Para,
    Cada,
    Em,
    // Listas
    Adicione,
    Insira,
    Posicao,
    Remova,
    // Rotinas e funções
    Rotina,
    Funcao,
    Requer,
    Resulta,
    Devolva,
    Altera,
    // Operadores escritos por extenso
    E,
    Ou,
    Nao,
    Div,
    // Reservada para o sistema de bibliotecas
    Importe,
}

impl PalavraChave {
    /// Recebe a palavra já normalizada (minúsculas, sem acentos).
    pub fn de_texto(palavra: &str) -> Option<PalavraChave> {
        use PalavraChave::*;
        Some(match palavra {
            "inteiro" => Inteiro,
            "real" => Real,
            "texto" => Texto,
            "logico" => Logico,
            "lista" => Lista,
            "verdadeiro" => Verdadeiro,
            "falso" => Falso,
            "mostre" => Mostre,
            "pergunte" => Pergunte,
            "se" => Se,
            "caso" => Caso,
            "contrario" => Contrario,
            "contando" => Contando,
            "de" => De,
            "ate" => Ate,
            "decrescendo" => Decrescendo,
            "enquanto" => Enquanto,
            "repita" => Repita,
            "que" => Que,
            "para" => Para,
            "cada" => Cada,
            "em" => Em,
            "adicione" => Adicione,
            "insira" => Insira,
            "posicao" => Posicao,
            "remova" => Remova,
            "rotina" => Rotina,
            "funcao" => Funcao,
            "requer" => Requer,
            "resulta" => Resulta,
            "devolva" => Devolva,
            "altera" => Altera,
            "e" => E,
            "ou" => Ou,
            "nao" => Nao,
            "div" => Div,
            "importe" => Importe,
            _ => return None,
        })
    }

    /// Forma canônica, usada em mensagens de erro.
    pub fn como_texto(self) -> &'static str {
        use PalavraChave::*;
        match self {
            Inteiro => "inteiro",
            Real => "real",
            Texto => "texto",
            Logico => "logico",
            Lista => "lista",
            Verdadeiro => "verdadeiro",
            Falso => "falso",
            Mostre => "mostre",
            Pergunte => "pergunte",
            Se => "se",
            Caso => "caso",
            Contrario => "contrario",
            Contando => "contando",
            De => "de",
            Ate => "ate",
            Decrescendo => "decrescendo",
            Enquanto => "enquanto",
            Repita => "repita",
            Que => "que",
            Para => "para",
            Cada => "cada",
            Em => "em",
            Adicione => "adicione",
            Insira => "insira",
            Posicao => "posicao",
            Remova => "remova",
            Rotina => "rotina",
            Funcao => "funcao",
            Requer => "requer",
            Resulta => "resulta",
            Devolva => "devolva",
            Altera => "altera",
            E => "e",
            Ou => "ou",
            Nao => "nao",
            Div => "div",
            Importe => "importe",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TipoToken {
    // Literais
    NumeroInteiro(i64),
    NumeroReal(f64),
    Texto(Vec<ParteTexto>),
    Identificador(String),
    Palavra(PalavraChave),

    // Atribuição e comparação
    Atribuicao, // <-
    Igual,      // =
    Diferente,  // !=
    Maior,      // >
    Menor,      // <
    MaiorIgual, // >=
    MenorIgual, // <=

    // Aritméticos
    Mais,  // +
    Menos, // -
    Vezes, // *
    Barra, // /
    Resto, // %

    // Delimitadores
    AbreParenteses,
    FechaParenteses,
    AbreColchete,
    FechaColchete,
    AbreChave,
    FechaChave,
    PontoEVirgula,

    /// Quebra de linha: fim de instrução.
    NovaLinha,
    /// Fim do arquivo.
    Fim,
}

impl TipoToken {
    /// Descrição do token para mensagens de erro ("Encontrei ...").
    pub fn descrever(&self) -> String {
        match self {
            TipoToken::NumeroInteiro(n) => format!("o número {n}"),
            TipoToken::NumeroReal(_) => "um número real".to_string(),
            TipoToken::Texto(_) => "um texto".to_string(),
            TipoToken::Identificador(nome) => format!("\"{nome}\""),
            TipoToken::Palavra(p) => format!("\"{}\"", p.como_texto()),
            TipoToken::Atribuicao => "\"<-\"".to_string(),
            TipoToken::Igual => "\"=\"".to_string(),
            TipoToken::Diferente => "\"!=\"".to_string(),
            TipoToken::Maior => "\">\"".to_string(),
            TipoToken::Menor => "\"<\"".to_string(),
            TipoToken::MaiorIgual => "\">=\"".to_string(),
            TipoToken::MenorIgual => "\"<=\"".to_string(),
            TipoToken::Mais => "\"+\"".to_string(),
            TipoToken::Menos => "\"-\"".to_string(),
            TipoToken::Vezes => "\"*\"".to_string(),
            TipoToken::Barra => "\"/\"".to_string(),
            TipoToken::Resto => "\"%\"".to_string(),
            TipoToken::AbreParenteses => "\"(\"".to_string(),
            TipoToken::FechaParenteses => "\")\"".to_string(),
            TipoToken::AbreColchete => "\"[\"".to_string(),
            TipoToken::FechaColchete => "\"]\"".to_string(),
            TipoToken::AbreChave => "\"{\"".to_string(),
            TipoToken::FechaChave => "\"}\"".to_string(),
            TipoToken::PontoEVirgula => "\";\"".to_string(),
            TipoToken::NovaLinha => "o fim da linha".to_string(),
            TipoToken::Fim => "o fim do arquivo".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tipo: TipoToken,
    pub linha: usize,
    pub coluna: usize,
}
