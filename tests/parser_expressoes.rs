//! Testes do parser de expressões da Rubra.

use rubra::ast::{Posicao, TipoExpressao};
use rubra::diagnostico::Diagnostico;
use rubra::parser::analisar_expressao;

/// Árvore em forma compacta: `10 + 2 * 3` → `(+ 10 (* 2 3))`.
fn arvore(fonte: &str) -> String {
    analisar_expressao(fonte)
        .unwrap_or_else(|e| panic!("erro inesperado em {fonte:?}:\n{}", e.formatar(fonte)))
        .to_string()
}

fn erro(fonte: &str) -> Diagnostico {
    match analisar_expressao(fonte) {
        Ok(e) => panic!("era esperado um erro em {fonte:?}, mas veio: {e}"),
        Err(e) => e,
    }
}

// ----------------------------------------------------------------------
// Valores
// ----------------------------------------------------------------------

#[test]
fn valores_literais() {
    assert_eq!(arvore("16"), "16");
    assert_eq!(arvore("8,5"), "8,5");
    assert_eq!(arvore("\"Ana\""), "\"Ana\"");
    assert_eq!(arvore("verdadeiro"), "verdadeiro");
    assert_eq!(arvore("falso"), "falso");
    assert_eq!(arvore("idade"), "idade");
}

#[test]
fn texto_com_interpolacao_preserva_partes() {
    assert_eq!(arvore("\"Aluno: {nome}\""), "\"Aluno: {nome}\"");
    assert_eq!(arvore("\"Use {{nome}}\""), "\"Use {{nome}}\"");
}

// ----------------------------------------------------------------------
// Precedência
// ----------------------------------------------------------------------

#[test]
fn precedencia_matematica() {
    assert_eq!(arvore("10 + 2 * 3"), "(+ 10 (* 2 3))");
    assert_eq!(arvore("(10 + 2) * 3"), "(* (+ 10 2) 3)");
    assert_eq!(arvore("10 - 4 - 3"), "(- (- 10 4) 3)");
    assert_eq!(arvore("20 / 2 * 5"), "(* (/ 20 2) 5)");
    assert_eq!(arvore("7 % 3 + 1"), "(+ (% 7 3) 1)");
}

#[test]
fn divisao_inteira_tem_precedencia_de_produto() {
    assert_eq!(arvore("7 div 2"), "(div 7 2)");
    assert_eq!(arvore("1 + 7 div 2 * 3"), "(+ 1 (* (div 7 2) 3))");
}

#[test]
fn menos_unario() {
    assert_eq!(arvore("-5"), "(- 5)");
    assert_eq!(arvore("-2 * 3"), "(* (- 2) 3)");
    assert_eq!(arvore("10 - -2"), "(- 10 (- 2))");
    assert_eq!(arvore("x < -1"), "(< x (- 1))");
}

#[test]
fn comparacao_abaixo_da_aritmetica() {
    assert_eq!(arvore("a + 1 >= b * 2"), "(>= (+ a 1) (* b 2))");
    assert_eq!(arvore("media >= 7"), "(>= media 7)");
}

#[test]
fn logicos() {
    assert_eq!(
        arvore("idade >= 12 e idade <= 17"),
        "(e (>= idade 12) (<= idade 17))"
    );
    // e tem precedência sobre ou
    assert_eq!(arvore("a ou b e c"), "(ou a (e b c))");
    assert_eq!(arvore("(a ou b) e c"), "(e (ou a b) c)");
    assert_eq!(
        arvore("idade >= 18 e possuiDocumento"),
        "(e (>= idade 18) possuiDocumento)"
    );
}

#[test]
fn nao_vale_para_a_comparacao_inteira() {
    assert_eq!(arvore("nao bloqueado"), "(nao bloqueado)");
    assert_eq!(arvore("não bloqueado"), "(nao bloqueado)");
    assert_eq!(arvore("nao idade > 18"), "(nao (> idade 18))");
    assert_eq!(arvore("nao a e b"), "(e (nao a) b)");
    assert_eq!(arvore("a ou nao b"), "(ou a (nao b))");
    assert_eq!(arvore("nao nao a"), "(nao (nao a))");
}

#[test]
fn nao_dentro_de_conta_pede_parenteses() {
    let e = erro("1 + nao a");
    assert_eq!(e.coluna, 5);
    assert!(e.mensagem.contains("parênteses"), "{}", e.mensagem);
    assert_eq!(arvore("a = (nao b)"), "(= a (nao b))");
}

#[test]
fn igualdade_e_comparacao_misturadas() {
    assert_eq!(arvore("a > b = verdadeiro"), "(= (> a b) verdadeiro)");
}

#[test]
fn comparacoes_encadeadas_dao_erro_didatico() {
    let e = erro("1 < x < 5");
    assert_eq!(e.coluna, 7);
    assert!(e.mensagem.contains("1 < x e x < 5"), "{}", e.mensagem);

    let e = erro("a = b = c");
    assert!(e.mensagem.contains("encadear"), "{}", e.mensagem);

    // Com parênteses, a intenção fica explícita e é aceita.
    assert_eq!(arvore("(1 < x) = verdadeiro"), "(= (< 1 x) verdadeiro)");
}

// ----------------------------------------------------------------------
// Listas, índices e chamadas
// ----------------------------------------------------------------------

#[test]
fn listas_literais() {
    assert_eq!(arvore("[10; 20; 30]"), "[10; 20; 30]");
    assert_eq!(arvore("[7,5; 8,75; 9,25]"), "[7,5; 8,75; 9,25]");
    assert_eq!(arvore("[]"), "[]");
    assert_eq!(arvore("[a + 1; b * 2]"), "[(+ a 1); (* b 2)]");
}

#[test]
fn acesso_por_indice() {
    assert_eq!(arvore("nomes[1]"), "nomes[1]");
    assert_eq!(arvore("numeros[i + 1] * 2"), "(* numeros[(+ i 1)] 2)");
}

#[test]
fn chamadas_de_funcao() {
    assert_eq!(arvore("somar(10,5; 20,75)"), "somar(10,5; 20,75)");
    assert_eq!(arvore("criarNumeros()"), "criarNumeros()");
    assert_eq!(arvore("tamanho(numeros)"), "tamanho(numeros)");
    assert_eq!(arvore("n * fatorial(n - 1)"), "(* n fatorial((- n 1)))");
    assert_eq!(arvore("media(7,5; 8,75) >= 7"), "(>= media(7,5; 8,75) 7)");
}

#[test]
fn pergunte() {
    assert_eq!(arvore("pergunte \"Nome:\""), "(pergunte \"Nome:\")");
    let e = erro("pergunte nome");
    assert!(e.mensagem.contains("entre aspas"), "{}", e.mensagem);
}

// ----------------------------------------------------------------------
// Quebras de linha
// ----------------------------------------------------------------------

#[test]
fn lista_em_varias_linhas() {
    let fonte = "[\n    \"Ana\";\n    \"Bruno\";\n    \"Carlos\"\n]";
    assert_eq!(arvore(fonte), "[\"Ana\"; \"Bruno\"; \"Carlos\"]");
}

#[test]
fn argumentos_em_varias_linhas() {
    let fonte = "mostrarResultado(\n    nome;\n    media\n)";
    assert_eq!(arvore(fonte), "mostrarResultado(nome; media)");
}

#[test]
fn expressao_em_varias_linhas_dentro_de_parenteses() {
    assert_eq!(arvore("(a +\n b)"), "(+ a b)");
}

#[test]
fn quebra_de_linha_encerra_a_expressao_fora_de_parenteses() {
    // "a" e "- 1" em linhas diferentes são duas instruções, e não "a - 1".
    let e = erro("a\n- 1");
    assert_eq!(e.linha, 2);
    assert!(
        e.mensagem.contains("apenas uma expressão"),
        "{}",
        e.mensagem
    );
}

// ----------------------------------------------------------------------
// Erros
// ----------------------------------------------------------------------

#[test]
fn parentese_nao_fechado() {
    let e = erro("(10 + 2");
    assert!(e.mensagem.contains("Esperava )"), "{}", e.mensagem);
    assert!(
        e.mensagem.contains("Encontrei o fim do arquivo"),
        "{}",
        e.mensagem
    );
}

#[test]
fn lista_sem_ponto_e_virgula() {
    let e = erro("[10 20]");
    assert_eq!(e.coluna, 5);
    assert!(
        e.mensagem.contains("Separe os itens com ;"),
        "{}",
        e.mensagem
    );
    assert!(e.mensagem.contains("o número 20"), "{}", e.mensagem);
}

#[test]
fn operador_sem_valor() {
    let e = erro("10 +");
    assert!(e.mensagem.contains("Esperava um valor"), "{}", e.mensagem);
}

#[test]
fn duas_expressoes_na_mesma_linha() {
    let e = erro("a b");
    assert_eq!(e.coluna, 3);
    assert!(e.mensagem.contains("fim da instrução"), "{}", e.mensagem);
}

#[test]
fn atribuicao_colada_da_dica_de_numero_negativo() {
    let e = erro("x<-1");
    assert_eq!(e.coluna, 2);
    assert!(e.mensagem.contains("x < -1"), "{}", e.mensagem);
}

// ----------------------------------------------------------------------
// Posições (usadas pelos erros de execução, como divisão por zero)
// ----------------------------------------------------------------------

#[test]
fn posicao_da_binaria_eh_a_do_operador() {
    // Em "mostre a / b", o erro de divisão por zero aponta o "/".
    let e = analisar_expressao("a / b").unwrap();
    assert_eq!(
        e.posicao,
        Posicao {
            linha: 1,
            coluna: 3
        }
    );
}

#[test]
fn posicao_do_acesso_a_lista_eh_a_do_colchete() {
    let e = analisar_expressao("numeros[3]").unwrap();
    assert!(matches!(e.tipo, TipoExpressao::AcessoLista { .. }));
    assert_eq!(
        e.posicao,
        Posicao {
            linha: 1,
            coluna: 8
        }
    );
}
