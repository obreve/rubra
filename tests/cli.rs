//! Testes da linha de comando `rubra`.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

fn rubra() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rubra"))
}

fn texto(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

/// Grava o programa num arquivo temporário e devolve o caminho.
fn arquivo(nome: &str, fonte: &str) -> PathBuf {
    let pasta = std::env::temp_dir().join(format!("rubra-cli-{}-{nome}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let caminho = pasta.join(format!("{nome}.rubra"));
    std::fs::write(&caminho, fonte).unwrap();
    caminho
}

fn executar(args: &[&str], entrada: &str) -> Output {
    let mut filho = rubra()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("executar rubra");
    filho
        .stdin
        .take()
        .unwrap()
        .write_all(entrada.as_bytes())
        .unwrap();
    filho.wait_with_output().unwrap()
}

#[test]
fn versao() {
    let r = executar(&["--versao"], "");
    assert!(r.status.success());
    assert_eq!(
        texto(&r.stdout).trim(),
        format!("Rubra {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn ajuda() {
    let r = executar(&["--ajuda"], "");
    assert!(r.status.success());
    let saida = texto(&r.stdout);
    for trecho in [
        "rubra arquivo.rubra",
        "rubra --verificar arquivo.rubra",
        "rubra --versao",
        "rubra --ajuda",
    ] {
        assert!(saida.contains(trecho), "faltou {trecho:?} em:\n{saida}");
    }
}

#[test]
fn sem_argumentos() {
    let r = executar(&[], "");
    assert!(!r.status.success());
    let erro = texto(&r.stderr);
    assert!(
        erro.contains("Nenhum arquivo Rubra foi informado"),
        "{erro}"
    );
    assert!(erro.contains("rubra --ajuda"), "{erro}");
}

#[test]
fn opcao_desconhecida_e_verificar_sem_arquivo() {
    let r = executar(&["--xyz"], "");
    assert!(!r.status.success());
    assert!(texto(&r.stderr).contains("Opção desconhecida: --xyz"));

    let r = executar(&["--verificar"], "");
    assert!(!r.status.success());
    assert!(texto(&r.stderr).contains("precisa de um arquivo .rubra"));
}

#[test]
fn arquivo_inexistente_e_extensao_errada() {
    let r = executar(&["nao-existe.rubra"], "");
    assert!(!r.status.success());
    assert!(texto(&r.stderr).contains("Arquivo não encontrado"));

    let r = executar(&["programa.txt"], "");
    assert!(!r.status.success());
    assert!(texto(&r.stderr).contains("não tem a extensão .rubra"));
}

#[test]
fn executa_programa() {
    let caminho = arquivo(
        "executa",
        "inteiro numero <- 10\nmostre numero\nmostre \"Média: {numero}\"",
    );
    let r = executar(&[caminho.to_str().unwrap()], "");
    assert!(r.status.success(), "{}", texto(&r.stderr));
    assert_eq!(texto(&r.stdout), "10\nMédia: 10\n");
}

#[test]
fn verificar_programa_valido_nao_executa() {
    let caminho = arquivo("verifica-ok", "inteiro numero <- 10\nmostre numero");
    let r = executar(&["--verificar", caminho.to_str().unwrap()], "");
    assert!(r.status.success());
    let saida = texto(&r.stdout);
    assert!(saida.contains("Programa válido"), "{saida}");
    assert!(
        !saida.contains("10"),
        "o programa não deveria ter sido executado:\n{saida}"
    );
}

#[test]
fn verificar_erro_de_sintaxe_e_de_tipo() {
    let caminho = arquivo("verifica-sintaxe", "inteiro numero <- (10 + 2");
    let r = executar(&["--verificar", caminho.to_str().unwrap()], "");
    assert!(!r.status.success());
    assert!(texto(&r.stderr).contains("Erro de sintaxe na linha 1"));

    let caminho = arquivo("verifica-tipo", "inteiro numero <- \"dez\"");
    let r = executar(&["--verificar", caminho.to_str().unwrap()], "");
    assert!(!r.status.success());
    assert!(texto(&r.stderr).contains("aceita apenas valores inteiros"));
}

#[test]
fn erro_de_execucao_mostra_trecho_e_marcador() {
    let caminho = arquivo("divisao", "inteiro a <- 10\ninteiro b <- 0\nmostre a / b");
    let r = executar(&[caminho.to_str().unwrap()], "");
    assert!(!r.status.success());
    let erro = texto(&r.stderr);
    assert!(erro.contains("Erro na linha 3, coluna 10."), "{erro}");
    assert!(erro.contains("3 | mostre a / b"), "{erro}");
    assert!(erro.contains("dividir por zero"), "{erro}");
}

#[test]
fn entrada_pelo_teclado_com_varias_respostas_de_uma_vez() {
    let caminho = arquivo(
        "entrada",
        "texto nome <- pergunte \"Nome:\"\ninteiro idade <- pergunte \"Idade:\"\n\
         real media <- pergunte \"Média:\"\nlogico ativo <- pergunte \"Ativo?\"\n\
         mostre \"{nome} {idade} {media} {ativo}\"",
    );
    let r = executar(&[caminho.to_str().unwrap()], "Ana\n16\n8,5\nnão\n");
    assert!(r.status.success(), "{}", texto(&r.stderr));
    assert!(
        texto(&r.stdout).ends_with("Ana 16 8,5 falso\n"),
        "{}",
        texto(&r.stdout)
    );
}

#[test]
fn entrada_invalida() {
    let caminho = arquivo(
        "entrada-invalida",
        "real media <- pergunte \"Média:\"\nmostre media",
    );
    let r = executar(&[caminho.to_str().unwrap()], "8.5\n");
    assert!(!r.status.success());
    let erro = texto(&r.stderr);
    assert!(erro.contains("vírgula como separador decimal"), "{erro}");
}

#[test]
fn arvore_e_tokens() {
    let caminho = arquivo("arvore", "mostre 1 + 2 * 3");
    let r = executar(&["--arvore", caminho.to_str().unwrap()], "");
    assert_eq!(texto(&r.stdout).trim(), "(mostre (+ 1 (* 2 3)))");

    let r = executar(&["--tokens", caminho.to_str().unwrap()], "");
    assert!(r.status.success());
    assert!(texto(&r.stdout).contains("Palavra(Mostre)"));
}
