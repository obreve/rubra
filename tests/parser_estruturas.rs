//! Testes do parser: condições, laços, listas, rotinas e funções.

use rubra::diagnostico::Diagnostico;
use rubra::parser::analisar;

fn arvore(fonte: &str) -> String {
    analisar(fonte)
        .unwrap_or_else(|e| panic!("erro inesperado em {fonte:?}:\n{}", e.formatar(fonte)))
        .to_string()
}

fn erro(fonte: &str) -> Diagnostico {
    match analisar(fonte) {
        Ok(p) => panic!("era esperado um erro em {fonte:?}, mas veio:\n{p}"),
        Err(e) => e,
    }
}

// ----------------------------------------------------------------------
// se / caso / caso contrario
// ----------------------------------------------------------------------

#[test]
fn se_simples() {
    assert_eq!(
        arvore("se media >= 7 {\n    mostre \"Aprovado\"\n}"),
        "(se (>= media 7) {(mostre \"Aprovado\")})"
    );
}

#[test]
fn se_caso_caso_contrario() {
    let fonte = r#"se media >= 7 {
    mostre "Aprovado"
}
caso media >= 5 {
    mostre "Recuperação"
}
caso contrario {
    mostre "Reprovado"
}"#;
    assert_eq!(
        arvore(fonte),
        "(se (>= media 7) {(mostre \"Aprovado\")} caso (>= media 5) {(mostre \"Recuperação\")} contrario {(mostre \"Reprovado\")})"
    );
}

#[test]
fn caso_na_mesma_linha_e_chave_na_linha_seguinte() {
    assert_eq!(
        arvore("se a {\n} caso contrário {\n}"),
        "(se a {} contrario {})"
    );
    assert_eq!(arvore("se a\n{\n    mostre 1\n}"), "(se a {(mostre 1)})");
}

#[test]
fn caso_contrario_deve_ser_o_ultimo() {
    let e = erro("se a {\n}\ncaso contrario {\n}\ncaso b {\n}");
    assert_eq!(e.linha, 5);
    assert!(e.mensagem.contains("última alternativa"), "{}", e.mensagem);
}

#[test]
fn se_sem_condicao_e_sem_chave() {
    assert!(erro("se {\n}").mensagem.contains("escreva a condição"));
    let e = erro("se a > 1\n    mostre 1");
    assert!(
        e.mensagem.contains("Esperava { para abrir o bloco de se"),
        "{}",
        e.mensagem
    );
}

#[test]
fn bloco_nao_fechado_aponta_a_abertura() {
    let e = erro("se a {\n    mostre 1\n");
    assert_eq!((e.linha, e.coluna), (1, 6));
    assert!(e.mensagem.contains("não foi fechado"), "{}", e.mensagem);
}

#[test]
fn atribuicao_colada_na_condicao() {
    let e = erro("se x<-1 {\n}");
    assert!(e.mensagem.contains("x < -1"), "{}", e.mensagem);
}

#[test]
fn blocos_aninhados() {
    let fonte = "se a {\n    se b {\n        mostre 1\n    }\n    caso contrario {\n        mostre 2\n    }\n}";
    assert_eq!(
        arvore(fonte),
        "(se a {(se b {(mostre 1)} contrario {(mostre 2)})})"
    );
}

// ----------------------------------------------------------------------
// Laços
// ----------------------------------------------------------------------

#[test]
fn contando_crescente_e_decrescendo() {
    assert_eq!(
        arvore("contando i de 1 ate 10 {\n    mostre i\n}"),
        "(contando i 1 sobe 10 {(mostre i)})"
    );
    assert_eq!(
        arvore("contando i de 10 até 1 decrescendo {\n}"),
        "(contando i 10 desce 1 {})"
    );
    assert_eq!(
        arvore("contando i de 1 ate tamanho(numeros) {\n}"),
        "(contando i 1 sobe tamanho(numeros) {})"
    );
}

#[test]
fn contando_com_erros() {
    assert!(
        erro("contando de 1 ate 3 {\n}")
            .mensagem
            .contains("palavra reservada")
    );
    assert!(
        erro("contando i 1 ate 3 {\n}")
            .mensagem
            .contains("Esperava de")
    );
    assert!(
        erro("contando i de 1 a 3 {\n}")
            .mensagem
            .contains("Esperava ate")
    );
}

#[test]
fn para_i_de_sugere_contando() {
    let e = erro("para i de 1 ate 10 {\n}");
    assert!(
        e.mensagem.contains("contando i de 1 ate 10"),
        "{}",
        e.mensagem
    );
}

#[test]
fn enquanto() {
    assert_eq!(
        arvore("enquanto contador <= 5 {\n    contador <- contador + 1\n}"),
        "(enquanto (<= contador 5) {(atribui contador (+ contador 1))})"
    );
}

#[test]
fn repita_ate_que() {
    assert_eq!(
        arvore("repita {\n    numero <- numero + 1\n} ate que numero > 5"),
        "(repita {(atribui numero (+ numero 1))} ate (> numero 5))"
    );
    assert_eq!(arvore("repita {\n}\naté que x"), "(repita {} ate x)");
    assert!(erro("repita {\n} ate x").mensagem.contains("Esperava que"));
    assert!(erro("repita {\n}\nmostre 1").mensagem.contains("ate que"));
}

#[test]
fn para_cada() {
    assert_eq!(
        arvore("para cada aluno em alunos {\n    mostre aluno\n}"),
        "(para-cada aluno alunos {(mostre aluno)})"
    );
    assert!(
        erro("para cada x de lista {\n}")
            .mensagem
            .contains("Esperava em")
    );
}

// ----------------------------------------------------------------------
// Listas
// ----------------------------------------------------------------------

#[test]
fn adicione_insira_remova() {
    assert_eq!(arvore("adicione 40 em numeros"), "(adicione 40 numeros)");
    assert_eq!(
        arvore("insira 15 na posicao 2 de numeros"),
        "(insira 15 numeros[2])"
    );
    assert_eq!(
        arvore("insira \"Bruno\" na posição i + 1 de nomes"),
        "(insira \"Bruno\" nomes[(+ i 1)])"
    );
    assert_eq!(arvore("remova numeros[2]"), "(remova numeros[2])");
}

#[test]
fn adicione_com_posicao_orienta_para_insira() {
    let e = erro("adicione 15 em numeros[2]");
    assert!(
        e.mensagem.contains("insira 15 na posicao 2 de numeros"),
        "{}",
        e.mensagem
    );
}

#[test]
fn erros_de_insira_e_remova() {
    assert!(erro("insira 15 em numeros").mensagem.contains("na posicao"));
    assert!(
        erro("insira 15 na 2 de numeros")
            .mensagem
            .contains("posicao depois de na")
    );
    assert!(
        erro("remova numeros")
            .mensagem
            .contains("remova numeros[2]")
    );
}

// ----------------------------------------------------------------------
// Rotinas e funções
// ----------------------------------------------------------------------

#[test]
fn rotina_sem_e_com_parametros() {
    assert_eq!(
        arvore("rotina testar {\n    mostre 1\n}"),
        "(rotina testar () {(mostre 1)})"
    );
    assert_eq!(
        arvore("rotina mostrarAluno requer (texto nome; inteiro idade; real media) {\n}"),
        "(rotina mostrarAluno (texto nome; inteiro idade; real media) {})"
    );
}

#[test]
fn parametros_em_varias_linhas_e_lista() {
    let fonte = "rotina mostrarResultado requer (\n    texto nome;\n    lista notas\n) {\n}";
    assert_eq!(
        arvore(fonte),
        "(rotina mostrarResultado (texto nome; lista notas) {})"
    );
}

#[test]
fn parametros_altera() {
    assert_eq!(
        arvore("rotina trocar requer (altera inteiro a; altera inteiro b) {\n}"),
        "(rotina trocar (altera inteiro a; altera inteiro b) {})"
    );
    assert_eq!(
        arvore("rotina ordenar requer (altera lista v) {\n}"),
        "(rotina ordenar (altera lista v) {})"
    );
}

#[test]
fn funcoes() {
    assert_eq!(
        arvore("funcao somar requer (real a; real b) resulta em real {\n    devolva a + b\n}"),
        "(funcao somar (real a; real b) -> real {(devolva (+ a b))})"
    );
    assert_eq!(
        arvore("funcao criarNumeros resulta em lista inteiro {\n    devolva [10; 20; 30]\n}"),
        "(funcao criarNumeros () -> lista inteiro {(devolva [10; 20; 30])})"
    );
}

#[test]
fn devolva_sem_valor_em_rotina() {
    assert_eq!(
        arvore("rotina r {\n    se a {\n        devolva\n    }\n    mostre 1\n}"),
        "(rotina r () {(se a {(devolva)}) (mostre 1)})"
    );
}

#[test]
fn erros_de_devolva() {
    assert!(
        erro("devolva 1")
            .mensagem
            .contains("dentro de uma função ou rotina")
    );
    assert!(
        erro("rotina r {\n    devolva 1\n}")
            .mensagem
            .contains("não devolve valor")
    );
    assert!(
        erro("funcao f resulta em inteiro {\n    devolva\n}")
            .mensagem
            .contains("precisa devolver um valor")
    );
}

#[test]
fn erros_de_declaracao_de_subprogramas() {
    assert!(erro("funcao f {\n}").mensagem.contains("tipo do resultado"));
    assert!(
        erro("funcao f resulta em {\n}")
            .mensagem
            .contains("tipo do resultado")
    );
    assert!(
        erro("rotina r resulta em inteiro {\n}")
            .mensagem
            .contains("declare-a como funcao")
    );
    assert!(
        erro("rotina r(inteiro a) {\n}")
            .mensagem
            .contains("depois de requer")
    );
    assert!(
        erro("rotina r requer () {\n}")
            .mensagem
            .contains("não use requer")
    );
    assert!(
        erro("rotina r requer (inteiro a, inteiro b) {\n}")
            .mensagem
            .contains("use ;")
    );
    assert!(
        erro("rotina r requer (lista inteiro v) {\n}")
            .mensagem
            .contains("apenas \"lista\" e o nome")
    );
    assert!(
        erro("rotina r requer (inteiro a; real a) {\n}")
            .mensagem
            .contains("mais de uma vez")
    );
    assert!(
        erro("rotina tamanho {\n}")
            .mensagem
            .contains("função nativa")
    );
}

#[test]
fn subprograma_dentro_de_bloco() {
    let e = erro("se a {\n    rotina r {\n    }\n}");
    assert_eq!(e.linha, 2);
    assert!(
        e.mensagem.contains("fora de outros blocos"),
        "{}",
        e.mensagem
    );
    assert!(
        erro("rotina a {\n    rotina b {\n    }\n}")
            .mensagem
            .contains("fora de outros blocos")
    );
}

// ----------------------------------------------------------------------
// Exemplo integrado completo do manual
// ----------------------------------------------------------------------

#[test]
fn exemplo_integrado_do_manual() {
    let fonte = r#"funcao calcularMedia requer (real nota1; real nota2) resulta em real {
    devolva (nota1 + nota2) / 2
}

texto aluno <- "Ana"
real nota1 <- 7,5
real nota2 <- 8,75

real media <- calcularMedia(nota1; nota2)

lista real notas <- [nota1; nota2; media]

mostre "Aluno: {aluno}"
mostre "Média: {media}"
mostre notas

se media >= 7 {
    mostre "Aprovado"
}
caso media >= 5 {
    mostre "Recuperação"
}
caso contrario {
    mostre "Reprovado"
}
"#;
    let programa = analisar(fonte).unwrap();
    assert_eq!(programa.comandos.len(), 10);
}
