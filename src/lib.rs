//! Rubra: linguagem de programação educacional em português brasileiro.
//!
//! Etapas: lexer → parser → verificador → interpretador.

pub mod ast;
pub mod diagnostico;
pub mod interpretador;
pub mod lexer;
pub mod parser;
pub mod token;
pub mod valor;
pub mod verificador;

/// Analisa e verifica um programa, sem executar.
pub fn preparar(fonte: &str) -> Result<ast::Programa, diagnostico::Diagnostico> {
    let programa = parser::analisar(fonte)?;
    verificador::verificar(&programa)?;
    Ok(programa)
}

/// Versão vinda do Cargo.toml (substitui o antigo `src/versao.ts`).
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");

/// Pilha da thread que executa programas Rubra: permite recursão profunda
/// (até `interpretador::LIMITE_CHAMADAS`) sem estourar a pilha do Rust.
pub const PILHA_EXECUCAO: usize = 512 * 1024 * 1024;

/// Resultado de [`rodar`].
#[derive(Debug, Clone, PartialEq)]
pub struct Execucao {
    /// Tudo o que o programa escreveu (incluindo as perguntas do `pergunte`).
    pub saida: String,
    /// Mensagem de erro já formatada (linha, coluna, trecho e marcador), se houve erro.
    pub erro: Option<String>,
}

impl Execucao {
    /// Linhas escritas pelo `mostre`, sem a linha final vazia.
    pub fn linhas(&self) -> Vec<&str> {
        self.saida.lines().collect()
    }
}

/// Analisa e executa um programa com a entrada informada. Usado nos testes.
pub fn rodar(fonte: &str, entrada: &str) -> Execucao {
    let fonte = fonte.to_string();
    let entrada = entrada.to_string();
    std::thread::Builder::new()
        .stack_size(PILHA_EXECUCAO)
        .spawn(move || {
            let mut saida: Vec<u8> = Vec::new();
            let resultado = preparar(&fonte).and_then(|programa| {
                let mut leitor = std::io::Cursor::new(entrada.into_bytes());
                interpretador::executar(&programa, &mut leitor, &mut saida)
            });
            Execucao {
                saida: String::from_utf8_lossy(&saida).into_owned(),
                erro: resultado.err().map(|d| d.formatar(&fonte)),
            }
        })
        .expect("não foi possível criar a thread de execução")
        .join()
        .expect("a execução terminou de forma inesperada")
}
