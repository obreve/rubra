//! Testes do verificador: erros encontrados antes de executar.

use rubra::{preparar, rodar};

/// Erro do verificador (sem executar nada).
fn erro(fonte: &str) -> String {
    match preparar(fonte) {
        Ok(_) => panic!("era esperado um erro na verificação de:\n{fonte}"),
        Err(d) => d.formatar(fonte),
    }
}

fn valido(fonte: &str) {
    if let Err(d) = preparar(fonte) {
        panic!(
            "falso positivo:\n{}\n\nprograma:\n{fonte}",
            d.formatar(fonte)
        );
    }
}

fn contem(texto: &str, trecho: &str) {
    assert!(
        texto.contains(trecho),
        "esperava encontrar {trecho:?} em:\n{texto}"
    );
}

#[test]
fn erro_aparece_antes_de_qualquer_saida_ou_pergunta() {
    let fonte = "mostre \"início\"\ntexto nome <- pergunte \"Nome:\"\ninteiro idade <- nome";
    let r = rodar(fonte, "Ana\n");
    assert_eq!(r.saida, "", "nada deveria ter sido mostrado ou perguntado");
    let e = r.erro.unwrap();
    contem(&e, "Erro na linha 3, coluna 18.");
    contem(&e, "valores inteiros, mas recebeu texto");
}

#[test]
fn erro_dentro_de_funcao_nunca_chamada() {
    let e = erro("funcao f resulta em inteiro {\n    devolva \"x\"\n}\nmostre 1");
    contem(&e, "deve resultar em inteiro, mas devolveu texto");
}

#[test]
fn erro_dentro_de_ramo_que_nao_executaria() {
    let e = erro("se falso {\n    mostre naoExiste\n}");
    contem(&e, "Erro na linha 2, coluna 12.");
    contem(&e, "não foi declarada");
}

#[test]
fn erros_de_tipos() {
    contem(&erro("inteiro x <- 7 / 2"), "use div");
    contem(&erro("logico l <- 1 + 1"), "valores lógicos");
    contem(&erro("se 1 + 1 {\n}"), "verdadeiro ou falso");
    contem(&erro("mostre \"a\" - 1"), "só pode ser usado com números");
    contem(
        &erro("mostre 1 = \"1\""),
        "Não é possível comparar inteiro com texto",
    );
    contem(&erro("mostre 2,5 div 2"), "divisão inteira");
    contem(&erro("mostre nao 1"), "verdadeiro ou falso");
    contem(
        &erro("lista inteiro n <- [1; 2]\nmostre n + 1"),
        "diretamente com listas",
    );
    contem(&erro("contando i de 1 ate 2,5 {\n}"), "precisa ser inteiro");
}

#[test]
fn erros_de_listas() {
    contem(
        &erro("lista inteiro n <- [1; \"a\"]"),
        "A posição 2 de \"n\"",
    );
    contem(
        &erro("lista texto t\nlista inteiro n <- t"),
        "não pode receber uma lista texto",
    );
    contem(
        &erro("lista inteiro n\nadicione \"x\" em n"),
        "O novo elemento de \"n\"",
    );
    contem(
        &erro("lista inteiro n <- [1]\nmostre n[1,5]"),
        "precisa ser um número inteiro",
    );
    contem(&erro("inteiro x <- 1\nmostre x[1]"), "não é uma lista");
    contem(
        &erro("lista inteiro n <- [1]\nmostre \"{n}\""),
        "não listas",
    );
    contem(
        &erro("inteiro x <- 1\npara cada i em x {\n}"),
        "requer uma lista",
    );
}

#[test]
fn erros_de_chamadas() {
    let f =
        "funcao soma requer (inteiro a; inteiro b) resulta em inteiro {\n    devolva a + b\n}\n";
    contem(&erro(&format!("{f}mostre soma(1)")), "requer 2 parâmetro");
    contem(
        &erro(&format!("{f}mostre soma(1; \"2\")")),
        "O parâmetro \"b\" de \"soma\" aceita apenas valores inteiros",
    );
    contem(&erro(&format!("{f}soma(1; 2)")), "é uma função");
    contem(&erro("rotina r {\n}\ninteiro x <- r()"), "é uma rotina");
    contem(&erro("mostre naoExiste(1)"), "não foi encontrada");
    contem(
        &erro("rotina r requer (lista v) {\n}\nr(5)"),
        "requer uma lista",
    );
    contem(
        &erro("rotina r requer (altera inteiro a) {\n}\nr(1 + 1)"),
        "nome de uma variável",
    );
    contem(
        &erro("mostre tamanho(5)"),
        "só pode ser usada com uma lista",
    );
}

#[test]
fn variavel_do_bloco_nao_existe_fora_dele() {
    contem(
        &erro("se verdadeiro {\n    inteiro x <- 1\n}\nmostre x"),
        "não foi declarada",
    );
}

#[test]
fn funcao_ve_globais_declaradas_depois_dela() {
    valido("rotina mostrarTotal {\n    mostre total\n}\ninteiro total <- 10\nmostrarTotal()");
}

#[test]
fn funcao_nao_ve_locais_de_quem_chama() {
    contem(
        &erro(
            "rotina r {\n    mostre local\n}\nrotina p {\n    inteiro local <- 1\n    r()\n}\np()",
        ),
        "não foi declarada",
    );
}

#[test]
fn listas_genericas_nao_geram_falso_positivo() {
    valido(
        "funcao soma requer (lista v) resulta em real {\n    real s <- 0\n    para cada x em v {\n        s <- s + x\n    }\n    devolva s\n}\n\
         lista inteiro n <- [1; 2]\nlista texto t <- [\"a\"]\nmostre soma(n)",
    );
    valido(
        "rotina r requer (lista v) {\n    mostre v[1] + 1\n    adicione v[1] em v\n}\nlista real n <- [1,5]\nr(n)",
    );
}

#[test]
fn pergunte_assume_o_tipo_do_destino() {
    valido(
        "inteiro i <- pergunte \"?\"\nreal r <- pergunte \"?\"\nlogico l <- pergunte \"?\"\nmostre i + 1",
    );
    contem(
        &erro("mostre pergunte \"?\" + 1 > 2"),
        "só pode comparar números",
    );
}

#[test]
fn verificar_pela_linha_de_comando() {
    // O --verificar usa o mesmo verificador (conferido em tests/cli.rs).
    valido("inteiro numero <- 10\nmostre numero");
}
