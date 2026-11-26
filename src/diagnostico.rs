//! Diagnósticos: mensagens de erro com linha, coluna, trecho do código e marcador.
//!
//! Formato (erros de sintaxe começam com "Erro de sintaxe"):
//!
//! ```text
//! Erro na linha 4, coluna 10.
//!
//! 4 | mostre a / b
//!              ^
//!
//! Não é possível dividir por zero.
//! ```

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostico {
    /// Erro de sintaxe (encontrado antes de executar) ou de execução.
    pub sintaxe: bool,
    /// Linha, começando em 1.
    pub linha: usize,
    /// Coluna em caracteres (não em bytes), começando em 1.
    pub coluna: usize,
    pub mensagem: String,
}

impl Diagnostico {
    /// Erro encontrado durante a execução.
    pub fn novo(linha: usize, coluna: usize, mensagem: impl Into<String>) -> Self {
        Diagnostico {
            sintaxe: false,
            linha,
            coluna,
            mensagem: mensagem.into(),
        }
    }

    /// Erro de sintaxe, encontrado pelo lexer ou pelo parser antes de executar.
    pub fn de_sintaxe(mut self) -> Self {
        self.sintaxe = true;
        self
    }

    fn titulo(&self) -> &'static str {
        if self.sintaxe {
            "Erro de sintaxe"
        } else {
            "Erro"
        }
    }

    /// Monta a mensagem completa, com o trecho do código-fonte e o marcador `^`.
    pub fn formatar(&self, fonte: &str) -> String {
        let mut saida = format!(
            "{} na linha {}, coluna {}.\n",
            self.titulo(),
            self.linha,
            self.coluna
        );

        if let Some(texto_linha) = fonte.lines().nth(self.linha.saturating_sub(1)) {
            let texto_linha = texto_linha.trim_end_matches('\r');
            let prefixo = format!("{} | ", self.linha);
            let espacos = prefixo.chars().count() + self.coluna.saturating_sub(1);
            saida.push('\n');
            saida.push_str(&prefixo);
            saida.push_str(texto_linha);
            saida.push('\n');
            saida.push_str(&" ".repeat(espacos));
            saida.push_str("^\n");
        }

        saida.push('\n');
        saida.push_str(&self.mensagem);
        saida
    }
}

impl fmt::Display for Diagnostico {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} na linha {}, coluna {}: {}",
            self.titulo(),
            self.linha,
            self.coluna,
            self.mensagem
        )
    }
}

impl std::error::Error for Diagnostico {}
