//! Garante que todos os programas da pasta `exemplos/` continuam válidos.

use std::fs;
use std::path::Path;

use rubra::rodar;

/// Respostas digitadas para os exemplos que usam `pergunte`.
fn entrada_de(arquivo: &str) -> &'static str {
    match arquivo {
        "entrada.rubra" => "Ana\n16\n",
        "funcao-logica.rubra" => "7\n",
        "leitura.rubra" => "42\n",
        "nao.rubra" => "não\n",
        "rotina-media.rubra" | "media.rubra" => "Ana\n7,5\n8,75\n",
        "rotina.rubra" => "Márcio\n",
        "logica.rubra" => "20\nsim\n",
        "ou.rubra" => "15\nsim\n",
        _ => "",
    }
}

/// Exemplos feitos para demonstrar uma mensagem de erro.
fn erro_esperado(arquivo: &str) -> Option<&'static str> {
    match arquivo {
        "erro-localizado.rubra" => Some("dividir por zero"),
        "teste-lista-vazia-tipo.rubra" => Some("não pode receber uma lista texto"),
        _ => None,
    }
}

#[test]
fn todos_os_exemplos_executam() {
    let pasta = Path::new(env!("CARGO_MANIFEST_DIR")).join("exemplos");
    let mut arquivos: Vec<_> = fs::read_dir(&pasta)
        .expect("pasta exemplos")
        .map(|e| e.expect("arquivo").path())
        .filter(|p| p.extension().is_some_and(|e| e == "rubra"))
        .collect();
    arquivos.sort();
    assert!(arquivos.len() >= 34, "esperava pelo menos 34 exemplos");

    let mut falhas = Vec::new();
    for caminho in &arquivos {
        let nome = caminho.file_name().unwrap().to_string_lossy().to_string();
        let fonte = fs::read_to_string(caminho).expect("leitura do exemplo");
        let resultado = rodar(&fonte, entrada_de(&nome));

        match (erro_esperado(&nome), &resultado.erro) {
            (None, None) => {}
            (Some(trecho), Some(e)) if e.contains(trecho) && !e.starts_with("Erro de sintaxe") => {}
            (esperado, obtido) => falhas.push(format!(
                "{nome}: esperado {esperado:?}, obtido:\n{}",
                obtido.as_deref().unwrap_or("(sem erro)")
            )),
        }
    }
    assert!(
        falhas.is_empty(),
        "exemplos com problema:\n\n{}",
        falhas.join("\n\n")
    );
}

#[test]
fn integracao_final_produz_a_saida_esperada() {
    let caminho = Path::new(env!("CARGO_MANIFEST_DIR")).join("exemplos/integracao-final.rubra");
    let fonte = fs::read_to_string(caminho).unwrap();
    let r = rodar(&fonte, "");
    assert_eq!(r.erro, None);
    let esperado = "Aluno:\nAna\nMédia:\n8\nAprovado\nNotas:\n8\n7\n9\nNotas dobradas:\n[16; 14; 18]\n\
                    Notas originais:\n[8; 7; 9]\nDepois das inserções:\n[8; 6; 7; 9; 10]\n\
                    Depois da remoção:\n[6; 7; 9; 10]\nQuantidade de notas:\n4\nPrimeira nota:\n6\n\
                    Percorrendo por posição:\n6\n7\n9\n10\nEnquanto:\n1\n2\n3\nRepita:\n1\n2\n3\n\
                    Resultado final válido\n";
    assert_eq!(r.saida, esperado);
}
