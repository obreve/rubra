//! Lexer da Rubra: transforma o código-fonte em uma sequência de tokens.
//!
//! Regras principais:
//! - números reais usam vírgula decimal (`8,5`); ponto decimal é rejeitado;
//! - a vírgula só existe dentro de números; para separar valores usa-se `;`;
//! - palavras-chave ignoram acentos e maiúsculas (`não` = `nao` = `Nao`);
//! - nomes de variáveis, rotinas e funções não podem ter acento e diferenciam
//!   maiúsculas de minúsculas (`media` ≠ `Media`);
//! - textos aceitam interpolação de variáveis (`{nome}`) e chaves literais (`{{` e `}}`);
//! - a quebra de linha encerra a instrução.

use crate::diagnostico::Diagnostico;
use crate::token::{PalavraChave, ParteTexto, TipoToken, Token};

pub fn analisar(fonte: &str) -> Result<Vec<Token>, Diagnostico> {
    Lexer::novo(fonte)
        .analisar()
        .map_err(Diagnostico::de_sintaxe)
}

struct Lexer {
    caracteres: Vec<char>,
    posicao: usize,
    linha: usize,
    coluna: usize,
    tokens: Vec<Token>,
}

impl Lexer {
    fn novo(fonte: &str) -> Self {
        // Ignora o BOM que alguns editores do Windows colocam no início do arquivo.
        let fonte = fonte.strip_prefix('\u{feff}').unwrap_or(fonte);
        Lexer {
            caracteres: fonte.chars().collect(),
            posicao: 0,
            linha: 1,
            coluna: 1,
            tokens: Vec::new(),
        }
    }

    fn analisar(mut self) -> Result<Vec<Token>, Diagnostico> {
        while let Some(c) = self.atual() {
            let linha = self.linha;
            let coluna = self.coluna;

            match c {
                ' ' | '\t' | '\r' => {
                    self.avancar();
                }
                '\n' => {
                    self.avancar();
                    self.emitir(TipoToken::NovaLinha, linha, coluna);
                }
                '/' if self.proximo() == Some('/') => self.pular_comentario(),
                '0'..='9' => self.numero()?,
                '"' => self.texto()?,
                c if c.is_alphabetic() || c == '_' => self.palavra()?,
                _ => self.simbolo()?,
            }
        }

        self.emitir(TipoToken::Fim, self.linha, self.coluna);
        Ok(self.tokens)
    }

    // ------------------------------------------------------------------
    // Navegação
    // ------------------------------------------------------------------

    fn atual(&self) -> Option<char> {
        self.caracteres.get(self.posicao).copied()
    }

    fn proximo(&self) -> Option<char> {
        self.caracteres.get(self.posicao + 1).copied()
    }

    fn avancar(&mut self) -> Option<char> {
        let c = self.atual()?;
        self.posicao += 1;
        if c == '\n' {
            self.linha += 1;
            self.coluna = 1;
        } else {
            self.coluna += 1;
        }
        Some(c)
    }

    fn emitir(&mut self, tipo: TipoToken, linha: usize, coluna: usize) {
        self.tokens.push(Token {
            tipo,
            linha,
            coluna,
        });
    }

    fn erro<T>(
        &self,
        linha: usize,
        coluna: usize,
        mensagem: impl Into<String>,
    ) -> Result<T, Diagnostico> {
        Err(Diagnostico::novo(linha, coluna, mensagem))
    }

    // ------------------------------------------------------------------
    // Comentários
    // ------------------------------------------------------------------

    fn pular_comentario(&mut self) {
        while let Some(c) = self.atual() {
            if c == '\n' {
                break;
            }
            self.avancar();
        }
    }

    // ------------------------------------------------------------------
    // Números
    // ------------------------------------------------------------------

    fn numero(&mut self) -> Result<(), Diagnostico> {
        let linha = self.linha;
        let coluna = self.coluna;
        let mut digitos = String::new();

        while let Some(c @ '0'..='9') = self.atual() {
            digitos.push(c);
            self.avancar();
        }

        // Vírgula seguida imediatamente de dígito: número real (8,5).
        if self.atual() == Some(',') && matches!(self.proximo(), Some('0'..='9')) {
            self.avancar(); // ,
            let mut decimais = String::new();
            while let Some(c @ '0'..='9') = self.atual() {
                decimais.push(c);
                self.avancar();
            }
            self.verificar_ponto_apos_numero()?;
            self.verificar_letra_colada(linha, coluna)?;

            let valor: f64 = format!("{digitos}.{decimais}")
                .parse()
                .expect("dígitos válidos sempre formam um real");
            self.emitir(TipoToken::NumeroReal(valor), linha, coluna);
            return Ok(());
        }

        // Ponto seguido de dígito: o aluno usou a convenção americana (8.5).
        if self.atual() == Some('.') && matches!(self.proximo(), Some('0'..='9')) {
            let coluna_ponto = self.coluna;
            self.avancar(); // .
            let mut decimais = String::new();
            while let Some(c @ '0'..='9') = self.atual() {
                decimais.push(c);
                self.avancar();
            }
            return self.erro(
                linha,
                coluna_ponto,
                format!(
                    "A Rubra usa vírgula para números decimais. Escreva {digitos},{decimais} em vez de {digitos}.{decimais}."
                ),
            );
        }

        self.verificar_letra_colada(linha, coluna)?;

        match digitos.parse::<i64>() {
            Ok(valor) => {
                self.emitir(TipoToken::NumeroInteiro(valor), linha, coluna);
                Ok(())
            }
            Err(_) => self.erro(
                linha,
                coluna,
                format!(
                    "O número {digitos} é grande demais para um inteiro. O maior inteiro aceito é {}.",
                    i64::MAX
                ),
            ),
        }
    }

    fn verificar_ponto_apos_numero(&self) -> Result<(), Diagnostico> {
        if self.atual() == Some('.') && matches!(self.proximo(), Some('0'..='9')) {
            return self.erro(
                self.linha,
                self.coluna,
                "Um número real tem só uma vírgula decimal, e o ponto não é usado em números.",
            );
        }
        Ok(())
    }

    /// Detecta `10abc`: um número colado em letras.
    fn verificar_letra_colada(&self, linha: usize, coluna: usize) -> Result<(), Diagnostico> {
        if let Some(c) = self.atual()
            && (c.is_alphabetic() || c == '_')
        {
            return self.erro(
                linha,
                coluna,
                "Nomes não podem começar com número. Se isto é um número, separe-o com um espaço do que vem depois.",
            );
        }
        Ok(())
    }

    // ------------------------------------------------------------------
    // Textos e interpolação
    // ------------------------------------------------------------------

    fn texto(&mut self) -> Result<(), Diagnostico> {
        let linha = self.linha;
        let coluna = self.coluna;
        self.avancar(); // aspas de abertura

        let mut partes: Vec<ParteTexto> = Vec::new();
        let mut literal = String::new();

        loop {
            let Some(c) = self.atual() else {
                return self.erro(
                    linha,
                    coluna,
                    "Este texto não foi fechado. Coloque \" no final.",
                );
            };
            let linha_c = self.linha;
            let coluna_c = self.coluna;

            match c {
                '"' => {
                    self.avancar();
                    break;
                }
                '\n' => {
                    return self.erro(
                        linha,
                        coluna,
                        "Este texto não foi fechado antes do fim da linha. Coloque \" no final.",
                    );
                }
                '\\' => {
                    self.avancar();
                    let substituto = match self.atual() {
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some('"') => '"',
                        Some('\\') => '\\',
                        _ => {
                            return self.erro(
                                linha_c,
                                coluna_c,
                                "Sequência de escape desconhecida. Use \\n (nova linha), \\t (tabulação), \\\" (aspas) ou \\\\ (barra invertida).",
                            );
                        }
                    };
                    self.avancar();
                    literal.push(substituto);
                }
                '{' if self.proximo() == Some('{') => {
                    self.avancar();
                    self.avancar();
                    literal.push('{');
                }
                '}' if self.proximo() == Some('}') => {
                    self.avancar();
                    self.avancar();
                    literal.push('}');
                }
                '}' => {
                    return self.erro(
                        linha_c,
                        coluna_c,
                        "Chave } sem a chave { correspondente. Para mostrar uma chave no texto, use }}.",
                    );
                }
                '{' => {
                    if !literal.is_empty() {
                        partes.push(ParteTexto::Literal(std::mem::take(&mut literal)));
                    }
                    partes.push(self.interpolacao(linha_c, coluna_c)?);
                }
                _ => {
                    self.avancar();
                    literal.push(c);
                }
            }
        }

        if !literal.is_empty() || partes.is_empty() {
            partes.push(ParteTexto::Literal(literal));
        }

        self.emitir(TipoToken::Texto(partes), linha, coluna);
        Ok(())
    }

    /// Lê `{nome}` dentro de um texto. Só é permitido o nome de uma variável.
    fn interpolacao(
        &mut self,
        linha_chave: usize,
        coluna_chave: usize,
    ) -> Result<ParteTexto, Diagnostico> {
        self.avancar(); // {

        let mut conteudo = String::new();
        loop {
            match self.atual() {
                Some('}') => {
                    self.avancar();
                    break;
                }
                None | Some('\n') | Some('"') => {
                    return self.erro(
                        linha_chave,
                        coluna_chave,
                        "Chave { sem a chave } correspondente. Para mostrar uma chave no texto, use {{.",
                    );
                }
                Some(c) => {
                    conteudo.push(c);
                    self.avancar();
                }
            }
        }

        let espacos_antes = conteudo.chars().take_while(|c| c.is_whitespace()).count();
        let nome = conteudo.trim();
        let coluna_nome = coluna_chave + 1 + espacos_antes;

        if nome.is_empty() {
            return self.erro(
                linha_chave,
                coluna_chave,
                "As chaves { } estão vazias. Coloque dentro delas o nome de uma variável, como {nome}.",
            );
        }

        if !eh_nome_valido(nome) {
            if nome.chars().all(|c| c.is_alphanumeric() || c == '_') && possui_acento(nome) {
                return self.erro(linha_chave, coluna_nome, mensagem_acento(nome));
            }
            return self.erro(
                linha_chave,
                coluna_nome,
                format!(
                    "Dentro de {{ }} informe apenas o nome de uma variável. \
                     Para mostrar o resultado de \"{nome}\", guarde-o antes em uma variável e use o nome dela."
                ),
            );
        }

        if PalavraChave::de_texto(&normalizar(nome)).is_some() {
            return self.erro(
                linha_chave,
                coluna_nome,
                format!("\"{nome}\" é uma palavra da Rubra, não o nome de uma variável."),
            );
        }

        Ok(ParteTexto::Variavel {
            nome: nome.to_string(),
            linha: linha_chave,
            coluna: coluna_nome,
        })
    }

    // ------------------------------------------------------------------
    // Palavras-chave e nomes
    // ------------------------------------------------------------------

    fn palavra(&mut self) -> Result<(), Diagnostico> {
        let linha = self.linha;
        let coluna = self.coluna;
        let mut palavra = String::new();

        while let Some(c) = self.atual() {
            if c.is_alphanumeric() || c == '_' {
                palavra.push(c);
                self.avancar();
            } else {
                break;
            }
        }

        // Palavras-chave: sem diferença entre maiúsculas, minúsculas e acentos.
        if let Some(chave) = PalavraChave::de_texto(&normalizar(&palavra)) {
            self.emitir(TipoToken::Palavra(chave), linha, coluna);
            return Ok(());
        }

        // "senão" com acento cairia no erro de acento; a dica certa é outra.
        if normalizar(&palavra) == "senao" && palavra != "senao" {
            return self.erro(
                linha,
                coluna,
                "A Rubra não usa senão. Para a alternativa final, escreva caso contrario { ... }",
            );
        }

        // Nomes: só letras sem acento, dígitos e _.
        if !eh_nome_valido(&palavra) {
            if possui_acento(&palavra) {
                return self.erro(linha, coluna, mensagem_acento(&palavra));
            }
            return self.erro(
                linha,
                coluna,
                format!(
                    "\"{palavra}\" não é um nome válido. Use apenas letras sem acento, números e _, começando por letra ou _."
                ),
            );
        }

        self.emitir(TipoToken::Identificador(palavra), linha, coluna);
        Ok(())
    }

    // ------------------------------------------------------------------
    // Símbolos e operadores
    // ------------------------------------------------------------------

    fn simbolo(&mut self) -> Result<(), Diagnostico> {
        let linha = self.linha;
        let coluna = self.coluna;
        let c = self
            .avancar()
            .expect("simbolo() só é chamado com caractere disponível");
        let seguinte = self.atual();

        let tipo = match (c, seguinte) {
            ('<', Some('-')) => {
                self.avancar();
                TipoToken::Atribuicao
            }
            ('<', Some('=')) => {
                self.avancar();
                TipoToken::MenorIgual
            }
            ('>', Some('=')) => {
                self.avancar();
                TipoToken::MaiorIgual
            }
            ('!', Some('=')) => {
                self.avancar();
                TipoToken::Diferente
            }
            ('=', Some('=')) => {
                return self.erro(
                    linha,
                    coluna,
                    "Na Rubra, a igualdade usa um único =. Escreva a = b em vez de a == b.",
                );
            }
            ('=', Some('>')) | ('=', Some('<')) => {
                let outro = seguinte.unwrap();
                return self.erro(
                    linha,
                    coluna,
                    format!("Operador inválido. Você quis dizer {outro}= ?"),
                );
            }
            ('<', _) => TipoToken::Menor,
            ('>', _) => TipoToken::Maior,
            ('=', _) => TipoToken::Igual,
            ('+', _) => TipoToken::Mais,
            ('-', _) => TipoToken::Menos,
            ('*', _) => TipoToken::Vezes,
            ('/', _) => TipoToken::Barra,
            ('%', _) => TipoToken::Resto,
            ('(', _) => TipoToken::AbreParenteses,
            (')', _) => TipoToken::FechaParenteses,
            ('[', _) => TipoToken::AbreColchete,
            (']', _) => TipoToken::FechaColchete,
            ('{', _) => TipoToken::AbreChave,
            ('}', _) => TipoToken::FechaChave,
            (';', _) => TipoToken::PontoEVirgula,

            (',', _) => {
                return self.erro(
                    linha,
                    coluna,
                    "Na Rubra, a vírgula só aparece dentro de números decimais, como 8,5. \
                     Para separar valores, parâmetros ou itens de lista, use ;",
                );
            }
            ('.', _) => {
                return self.erro(linha, coluna, "O ponto não é usado na Rubra.");
            }
            ('!', _) => {
                return self.erro(
                    linha,
                    coluna,
                    "Para inverter um valor lógico, use nao (ou não).",
                );
            }
            ('&', _) => {
                return self.erro(
                    linha,
                    coluna,
                    "Para \"e\" lógico, escreva a palavra e. Exemplo: a > 0 e b > 0",
                );
            }
            ('|', _) => {
                return self.erro(
                    linha,
                    coluna,
                    "Para \"ou\" lógico, escreva a palavra ou. Exemplo: a > 0 ou b > 0",
                );
            }
            ('\'', _) => {
                return self.erro(
                    linha,
                    coluna,
                    "Textos usam aspas duplas: \"Ana\", e não 'Ana'.",
                );
            }
            ('“', _) | ('”', _) => {
                return self.erro(
                    linha,
                    coluna,
                    "Estas são aspas tipográficas (“ ”), comuns ao copiar de editores de texto. Use aspas retas: \"",
                );
            }
            _ => {
                return self.erro(linha, coluna, format!("Caractere inesperado: {c}"));
            }
        };

        self.emitir(tipo, linha, coluna);
        Ok(())
    }
}

// ----------------------------------------------------------------------
// Funções auxiliares
// ----------------------------------------------------------------------

/// Nome válido: começa com letra ASCII ou _, seguido de letras ASCII, dígitos ou _.
pub fn eh_nome_valido(nome: &str) -> bool {
    let mut chars = nome.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn possui_acento(palavra: &str) -> bool {
    palavra.chars().any(|c| remover_acento(c) != c)
}

fn mensagem_acento(palavra: &str) -> String {
    let sugestao: String = palavra.chars().map(remover_acento).collect();
    format!("Nomes não podem ter acento. Use {sugestao} em vez de {palavra}.")
}

/// Minúsculas e sem acentos. Usada para reconhecer palavras-chave.
pub fn normalizar(palavra: &str) -> String {
    palavra
        .chars()
        .flat_map(char::to_lowercase)
        .map(remover_acento)
        .collect()
}

/// Remove o acento das letras usadas em português (e de algumas vizinhas).
/// Equivale a decompor em NFD e descartar os diacríticos, sem depender de bibliotecas.
pub fn remover_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
        'ç' => 'c',
        'Ç' => 'C',
        'ñ' => 'n',
        'Ñ' => 'N',
        outro => outro,
    }
}
