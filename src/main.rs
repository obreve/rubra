//! Ferramenta de linha de comando da Rubra.

use std::process::ExitCode;

use rubra::token::TipoToken;
use rubra::{PILHA_EXECUCAO, VERSAO, interpretador, lexer, parser};

fn ajuda() -> String {
    format!(
        "Rubra {VERSAO}

Uso:
  rubra arquivo.rubra              executa o programa
  rubra --verificar arquivo.rubra  procura erros de sintaxe e de tipo sem executar
  rubra --arvore arquivo.rubra     mostra a árvore sintática (diagnóstico do parser)
  rubra --tokens arquivo.rubra     mostra os tokens (diagnóstico do lexer)
  rubra --versao                   mostra a versão
  rubra --ajuda                    mostra esta ajuda"
    )
}

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    if !caminho.ends_with(".rubra") {
        return Err(format!("O arquivo {caminho} não tem a extensão .rubra."));
    }
    std::fs::read_to_string(caminho).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => format!("Arquivo não encontrado: {caminho}"),
        std::io::ErrorKind::InvalidData => {
            format!("O arquivo {caminho} não está em UTF-8. Salve-o com a codificação UTF-8.")
        }
        _ => format!("Não foi possível ler {caminho}: {e}"),
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Modo {
    Executar,
    Verificar,
    Arvore,
    Tokens,
}

fn main() -> ExitCode {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = argumentos.iter().map(String::as_str).collect();

    match args.as_slice() {
        [] => {
            eprintln!(
                "Nenhum arquivo Rubra foi informado.\n\nPara executar: rubra arquivo.rubra\nPara ver os comandos: rubra --ajuda"
            );
            ExitCode::FAILURE
        }
        ["--ajuda"] => {
            println!("{}", ajuda());
            ExitCode::SUCCESS
        }
        ["--versao"] => {
            println!("Rubra {VERSAO}");
            ExitCode::SUCCESS
        }
        ["--verificar", caminho] => processar(caminho, Modo::Verificar),
        ["--arvore", caminho] => processar(caminho, Modo::Arvore),
        ["--tokens", caminho] => processar(caminho, Modo::Tokens),
        [opcao @ ("--verificar" | "--arvore" | "--tokens")] => {
            eprintln!(
                "O comando {opcao} precisa de um arquivo .rubra.\n\nExemplo: rubra {opcao} arquivo.rubra"
            );
            ExitCode::FAILURE
        }
        [caminho] if !caminho.starts_with("--") => processar(caminho, Modo::Executar),
        [opcao, ..] if opcao.starts_with("--") => {
            eprintln!(
                "Opção desconhecida: {opcao}\n\nUse rubra --ajuda para ver os comandos disponíveis."
            );
            ExitCode::FAILURE
        }
        _ => {
            eprintln!("Comando não reconhecido.\n\n{}", ajuda());
            ExitCode::FAILURE
        }
    }
}

fn processar(caminho: &str, modo: Modo) -> ExitCode {
    let fonte = match ler_arquivo(caminho) {
        Ok(f) => f,
        Err(mensagem) => {
            eprintln!("{mensagem}");
            return ExitCode::FAILURE;
        }
    };

    if modo == Modo::Tokens {
        return match lexer::analisar(&fonte) {
            Ok(tokens) => {
                for t in tokens.iter().filter(|t| t.tipo != TipoToken::NovaLinha) {
                    println!("{:>4}:{:<4} {:?}", t.linha, t.coluna, t.tipo);
                }
                ExitCode::SUCCESS
            }
            Err(d) => {
                eprintln!("{}", d.formatar(&fonte));
                ExitCode::FAILURE
            }
        };
    }

    if modo == Modo::Executar {
        return executar(fonte);
    }

    let analise = if modo == Modo::Verificar {
        rubra::preparar(&fonte)
    } else {
        parser::analisar(&fonte)
    };
    let programa = match analise {
        Ok(p) => p,
        Err(d) => {
            eprintln!("{}", d.formatar(&fonte));
            return ExitCode::FAILURE;
        }
    };

    match modo {
        Modo::Verificar => {
            println!("Programa válido. Nenhum erro de sintaxe ou de tipo encontrado.");
            ExitCode::SUCCESS
        }
        Modo::Arvore => {
            println!("{programa}");
            ExitCode::SUCCESS
        }
        Modo::Executar | Modo::Tokens => unreachable!("tratados acima"),
    }
}

/// Analisa e executa o programa numa thread com pilha grande, para permitir recursão profunda.
fn executar(fonte: String) -> ExitCode {
    let tarefa = std::thread::Builder::new()
        .stack_size(PILHA_EXECUCAO)
        .spawn(move || {
            let programa = match rubra::preparar(&fonte) {
                Ok(p) => p,
                Err(d) => {
                    eprintln!("{}", d.formatar(&fonte));
                    return ExitCode::FAILURE;
                }
            };
            let stdin = std::io::stdin();
            let mut entrada = stdin.lock();
            let stdout = std::io::stdout();
            let mut saida = std::io::BufWriter::new(stdout.lock());
            match interpretador::executar(&programa, &mut entrada, &mut saida) {
                Ok(()) => ExitCode::SUCCESS,
                Err(d) => {
                    use std::io::Write;
                    let _ = saida.flush();
                    drop(saida);
                    eprintln!("{}", d.formatar(&fonte));
                    ExitCode::FAILURE
                }
            }
        });
    match tarefa {
        Ok(t) => t.join().unwrap_or(ExitCode::FAILURE),
        Err(e) => {
            eprintln!("Não foi possível iniciar a execução: {e}");
            ExitCode::FAILURE
        }
    }
}
