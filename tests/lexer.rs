//! Testes do lexer da Rubra.

use rubra::diagnostico::Diagnostico;
use rubra::lexer::analisar;
use rubra::token::{PalavraChave as P, ParteTexto, TipoToken as T};

/// Tipos dos tokens, sem quebras de linha e sem o Fim.
fn tipos(fonte: &str) -> Vec<T> {
    analisar(fonte)
        .unwrap_or_else(|e| panic!("erro inesperado: {e}"))
        .into_iter()
        .map(|t| t.tipo)
        .filter(|t| *t != T::NovaLinha && *t != T::Fim)
        .collect()
}

fn erro(fonte: &str) -> Diagnostico {
    match analisar(fonte) {
        Ok(tokens) => panic!("era esperado um erro, mas veio: {tokens:?}"),
        Err(e) => e,
    }
}

fn id(nome: &str) -> T {
    T::Identificador(nome.to_string())
}

fn lit(s: &str) -> ParteTexto {
    ParteTexto::Literal(s.to_string())
}

// ----------------------------------------------------------------------
// Declarações e tipos
// ----------------------------------------------------------------------

#[test]
fn declaracoes_dos_quatro_tipos() {
    assert_eq!(
        tipos("inteiro idade <- 16"),
        vec![
            T::Palavra(P::Inteiro),
            id("idade"),
            T::Atribuicao,
            T::NumeroInteiro(16)
        ]
    );
    assert_eq!(
        tipos("real media <- 8,5"),
        vec![
            T::Palavra(P::Real),
            id("media"),
            T::Atribuicao,
            T::NumeroReal(8.5)
        ]
    );
    assert_eq!(
        tipos("texto nome <- \"Ana\""),
        vec![
            T::Palavra(P::Texto),
            id("nome"),
            T::Atribuicao,
            T::Texto(vec![lit("Ana")])
        ]
    );
    assert_eq!(
        tipos("logico ativo <- verdadeiro"),
        vec![
            T::Palavra(P::Logico),
            id("ativo"),
            T::Atribuicao,
            T::Palavra(P::Verdadeiro)
        ]
    );
}

// ----------------------------------------------------------------------
// Números brasileiros
// ----------------------------------------------------------------------

#[test]
fn virgula_decimal() {
    assert_eq!(tipos("102,3456"), vec![T::NumeroReal(102.3456)]);
    assert_eq!(tipos("0,5"), vec![T::NumeroReal(0.5)]);
}

#[test]
fn ponto_decimal_rejeitado_com_sugestao() {
    let e = erro("real valor <- 102.3456");
    assert_eq!((e.linha, e.coluna), (1, 18));
    assert!(e.mensagem.contains("102,3456"), "{}", e.mensagem);
}

#[test]
fn lista_de_reais_com_ponto_e_virgula() {
    assert_eq!(
        tipos("[7,5; 8,75; 9,25]"),
        vec![
            T::AbreColchete,
            T::NumeroReal(7.5),
            T::PontoEVirgula,
            T::NumeroReal(8.75),
            T::PontoEVirgula,
            T::NumeroReal(9.25),
            T::FechaColchete,
        ]
    );
}

#[test]
fn virgula_como_separador_da_erro_didatico() {
    let e = erro("media(a, b)");
    assert_eq!((e.linha, e.coluna), (1, 8));
    assert!(e.mensagem.contains("use ;"), "{}", e.mensagem);

    // vírgula seguida de espaço não forma número
    let e = erro("f(7, 5)");
    assert_eq!(e.coluna, 4);
}

#[test]
fn numero_colado_em_letra() {
    let e = erro("inteiro x <- 10abc");
    assert!(e.mensagem.contains("começar com número"), "{}", e.mensagem);
}

#[test]
fn inteiro_grande_demais() {
    let e = erro("99999999999999999999");
    assert!(e.mensagem.contains("grande demais"), "{}", e.mensagem);
}

// ----------------------------------------------------------------------
// Operadores
// ----------------------------------------------------------------------

#[test]
fn operadores() {
    assert_eq!(
        tipos("+ - * / % = != > < >= <= <-"),
        vec![
            T::Mais,
            T::Menos,
            T::Vezes,
            T::Barra,
            T::Resto,
            T::Igual,
            T::Diferente,
            T::Maior,
            T::Menor,
            T::MaiorIgual,
            T::MenorIgual,
            T::Atribuicao,
        ]
    );
}

#[test]
fn operadores_por_extenso() {
    assert_eq!(
        tipos("a e b ou nao c div 2"),
        vec![
            id("a"),
            T::Palavra(P::E),
            id("b"),
            T::Palavra(P::Ou),
            T::Palavra(P::Nao),
            id("c"),
            T::Palavra(P::Div),
            T::NumeroInteiro(2),
        ]
    );
}

#[test]
fn igualdade_dupla_rejeitada() {
    let e = erro("se a == 1 {");
    assert_eq!(e.coluna, 6);
    assert!(e.mensagem.contains("único ="), "{}", e.mensagem);
}

#[test]
fn operadores_de_outras_linguagens() {
    assert!(erro("a && b").mensagem.contains("palavra e"));
    assert!(erro("a || b").mensagem.contains("palavra ou"));
    assert!(erro("!a").mensagem.contains("nao"));
    assert!(erro("a => b").mensagem.contains(">="));
}

#[test]
fn menor_seguido_de_menos_vira_atribuicao() {
    // `x<-1` é atribuição; o parser dará a dica "você quis dizer x < -1?".
    assert_eq!(
        tipos("x<-1"),
        vec![id("x"), T::Atribuicao, T::NumeroInteiro(1)]
    );
    assert_eq!(
        tipos("x < -1"),
        vec![id("x"), T::Menor, T::Menos, T::NumeroInteiro(1)]
    );
}

// ----------------------------------------------------------------------
// Acentos, maiúsculas e nomes
// ----------------------------------------------------------------------

#[test]
fn palavras_chave_aceitam_acento() {
    assert_eq!(tipos("não"), vec![T::Palavra(P::Nao)]);
    assert_eq!(tipos("nao"), vec![T::Palavra(P::Nao)]);
    assert_eq!(tipos("até"), vec![T::Palavra(P::Ate)]);
    assert_eq!(tipos("função"), vec![T::Palavra(P::Funcao)]);
    assert_eq!(tipos("lógico"), vec![T::Palavra(P::Logico)]);
    assert_eq!(tipos("contrário"), vec![T::Palavra(P::Contrario)]);
}

#[test]
fn palavras_chave_ignoram_maiusculas() {
    assert_eq!(tipos("Mostre"), vec![T::Palavra(P::Mostre)]);
    assert_eq!(tipos("NÃO"), vec![T::Palavra(P::Nao)]);
}

#[test]
fn nomes_diferenciam_maiusculas() {
    assert_eq!(tipos("media Media"), vec![id("media"), id("Media")]);
    assert_eq!(tipos("proximaIdade"), vec![id("proximaIdade")]);
    assert_eq!(tipos("_total2"), vec![id("_total2")]);
}

#[test]
fn nome_com_acento_rejeitado_com_sugestao() {
    let e = erro("real média <- 8,5");
    assert_eq!((e.linha, e.coluna), (1, 6));
    assert!(
        e.mensagem.contains("Use media em vez de média"),
        "{}",
        e.mensagem
    );

    let e = erro("inteiro opção <- 1");
    assert!(e.mensagem.contains("Use opcao"), "{}", e.mensagem);
}

#[test]
fn contrario_eh_reservada() {
    // Evita a ambiguidade de `caso contrario {` com uma variável chamada contrario.
    assert_eq!(
        tipos("caso contrario {"),
        vec![T::Palavra(P::Caso), T::Palavra(P::Contrario), T::AbreChave]
    );
    assert_eq!(
        tipos("logico contrario"),
        vec![T::Palavra(P::Logico), T::Palavra(P::Contrario)]
    );
}

#[test]
fn palavras_de_lacos_listas_e_parametros() {
    assert_eq!(
        tipos("contando i de 10 ate 1 decrescendo {"),
        vec![
            T::Palavra(P::Contando),
            id("i"),
            T::Palavra(P::De),
            T::NumeroInteiro(10),
            T::Palavra(P::Ate),
            T::NumeroInteiro(1),
            T::Palavra(P::Decrescendo),
            T::AbreChave,
        ]
    );
    assert_eq!(tipos("altera"), vec![T::Palavra(P::Altera)]);
    assert_eq!(tipos("importe"), vec![T::Palavra(P::Importe)]);
}

// ----------------------------------------------------------------------
// Textos e interpolação
// ----------------------------------------------------------------------

#[test]
fn texto_simples_e_vazio() {
    assert_eq!(
        tipos("\"Olá, mundo!\""),
        vec![T::Texto(vec![lit("Olá, mundo!")])]
    );
    assert_eq!(tipos("\"\""), vec![T::Texto(vec![lit("")])]);
}

#[test]
fn interpolacao() {
    let tokens = analisar("mostre \"Aluno: {nome} | Idade: {idade}\"").unwrap();
    let T::Texto(partes) = &tokens[1].tipo else {
        panic!()
    };
    assert_eq!(
        partes,
        &vec![
            lit("Aluno: "),
            ParteTexto::Variavel {
                nome: "nome".into(),
                linha: 1,
                coluna: 17
            },
            lit(" | Idade: "),
            ParteTexto::Variavel {
                nome: "idade".into(),
                linha: 1,
                coluna: 33
            },
        ]
    );
}

#[test]
fn interpolacao_repetida() {
    let tokens = analisar("\"{nome} aparece novamente: {nome}\"").unwrap();
    let T::Texto(partes) = &tokens[0].tipo else {
        panic!()
    };
    assert_eq!(partes.len(), 3);
}

#[test]
fn chaves_literais() {
    let tokens = analisar("\"Use {{nome}} para mostrar {nome}.\"").unwrap();
    let T::Texto(partes) = &tokens[0].tipo else {
        panic!()
    };
    assert_eq!(partes[0], lit("Use {nome} para mostrar "));
    assert!(matches!(&partes[1], ParteTexto::Variavel { nome, .. } if nome == "nome"));
    assert_eq!(partes[2], lit("."));
}

#[test]
fn interpolacao_com_expressao_rejeitada() {
    let e = erro("mostre \"Próximo ano: {idade + 1}\"");
    assert_eq!(e.coluna, 23);
    assert!(
        e.mensagem.contains("apenas o nome de uma variável"),
        "{}",
        e.mensagem
    );
}

#[test]
fn interpolacao_com_acento_rejeitada() {
    let e = erro("mostre \"{média}\"");
    assert!(e.mensagem.contains("Use media"), "{}", e.mensagem);
}

#[test]
fn interpolacao_vazia_ou_aberta() {
    assert!(erro("\"{}\"").mensagem.contains("vazias"));
    assert!(erro("\"{nome\"").mensagem.contains("sem a chave }"));
    assert!(erro("\"nome}\"").mensagem.contains("sem a chave {"));
}

#[test]
fn sequencias_de_escape() {
    assert_eq!(
        tipos(r#""linha1\nlinha2 \"aspas\" \\ \t""#),
        vec![T::Texto(vec![lit("linha1\nlinha2 \"aspas\" \\ \t")])]
    );
    assert!(erro(r#""\q""#).mensagem.contains("escape"));
}

#[test]
fn texto_nao_fechado() {
    let e = erro("mostre \"Olá\nmostre 1");
    assert_eq!((e.linha, e.coluna), (1, 8));
    assert!(e.mensagem.contains("não foi fechado"));
}

#[test]
fn aspas_simples_e_tipograficas() {
    assert!(erro("'Ana'").mensagem.contains("aspas duplas"));
    assert!(erro("“Ana”").mensagem.contains("tipográficas"));
}

// ----------------------------------------------------------------------
// Comentários, linhas e posições
// ----------------------------------------------------------------------

#[test]
fn comentarios_sao_ignorados() {
    assert_eq!(
        tipos("// comentário\nmostre 1 // outro"),
        vec![T::Palavra(P::Mostre), T::NumeroInteiro(1)]
    );
}

#[test]
fn quebra_de_linha_gera_token() {
    let tokens = analisar("mostre 1\r\nmostre 2").unwrap();
    let quebras = tokens.iter().filter(|t| t.tipo == T::NovaLinha).count();
    assert_eq!(quebras, 1);
    assert_eq!((tokens[3].linha, tokens[3].coluna), (2, 1));
}

#[test]
fn colunas_contam_caracteres_e_nao_bytes() {
    // "ã" ocupa 2 bytes em UTF-8, mas é 1 coluna.
    let tokens = analisar("mostre \"ã\" + x").unwrap();
    let x = tokens.iter().find(|t| t.tipo == id("x")).unwrap();
    assert_eq!(x.coluna, 14);
}

#[test]
fn bom_do_windows_eh_ignorado() {
    assert_eq!(
        tipos("\u{feff}mostre 1"),
        vec![T::Palavra(P::Mostre), T::NumeroInteiro(1)]
    );
}

#[test]
fn caractere_inesperado() {
    let e = erro("inteiro x <- 1 @");
    assert_eq!(e.coluna, 16);
}

// ----------------------------------------------------------------------
// Diagnóstico formatado
// ----------------------------------------------------------------------

#[test]
fn erros_do_lexer_sao_de_sintaxe() {
    let fonte = "real x <- 8.5";
    let e = erro(fonte);
    assert!(e.sintaxe);
    assert!(
        e.formatar(fonte)
            .starts_with("Erro de sintaxe na linha 1, coluna 12.")
    );
}

#[test]
fn formato_do_diagnostico() {
    let fonte = "inteiro a <- 10\ninteiro b <- 0\n\nmostre a / b";
    let d = Diagnostico::novo(4, 10, "Não é possível dividir por zero.");
    assert_eq!(
        d.formatar(fonte),
        "Erro na linha 4, coluna 10.\n\n4 | mostre a / b\n             ^\n\nNão é possível dividir por zero."
    );
}

// ----------------------------------------------------------------------
// Programa completo (exemplo integrado do manual)
// ----------------------------------------------------------------------

#[test]
fn exemplo_integrado_do_manual() {
    let fonte = r#"funcao calcularMedia requer (real nota1; real nota2) resulta em real {
    devolva (nota1 + nota2) / 2
}

texto aluno <- pergunte "Aluno:"
real nota1 <- pergunte "Nota 1:"
real nota2 <- pergunte "Nota 2:"

real media <- calcularMedia(nota1; nota2)

lista real notas <- [nota1; nota2; media]

mostre "Aluno: {aluno}"
mostre "Média: {media}"

para cada n em notas {
    mostre n
}

repita {
    nota1 <- nota1 + 1
} até que nota1 > 10

se media >= 7 {
    mostre "Situação: aprovado"
}
caso media >= 5 {
    mostre "Situação: recuperação"
}
caso contrário {
    mostre "Situação: reprovado"
}
"#;
    let tokens = analisar(fonte).unwrap();
    assert_eq!(tokens.last().unwrap().tipo, T::Fim);
    assert!(tokens.iter().any(|t| t.tipo == T::Palavra(P::Contrario)));
    assert!(tokens.iter().any(|t| t.tipo == T::Palavra(P::Que)));
}
