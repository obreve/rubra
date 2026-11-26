//! Testes do parser de comandos: declarações, atribuições, `mostre` e chamadas.

use rubra::ast::Posicao;
use rubra::diagnostico::Diagnostico;
use rubra::parser::analisar;

/// Programa em forma compacta, uma instrução por linha.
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
// Declarações
// ----------------------------------------------------------------------

#[test]
fn declaracoes_dos_quatro_tipos() {
    let fonte =
        "inteiro idade <- 16\nreal media <- 8,5\ntexto nome <- \"Ana\"\nlogico ativo <- verdadeiro";
    assert_eq!(
        arvore(fonte),
        "(declara inteiro idade 16)\n\
         (declara real media 8,5)\n\
         (declara texto nome \"Ana\")\n\
         (declara logico ativo verdadeiro)"
    );
}

#[test]
fn declaracao_sem_valor() {
    assert_eq!(arvore("inteiro contador"), "(declara inteiro contador)");
}

#[test]
fn declaracao_com_expressao_e_pergunte() {
    assert_eq!(
        arvore("inteiro proximaIdade <- idade + 1"),
        "(declara inteiro proximaIdade (+ idade 1))"
    );
    assert_eq!(
        arvore("texto nome <- pergunte \"Nome:\""),
        "(declara texto nome (pergunte \"Nome:\"))"
    );
}

#[test]
fn declaracoes_de_listas() {
    assert_eq!(
        arvore("lista inteiro numeros <- [10; 20; 30]"),
        "(declara lista inteiro numeros [10; 20; 30])"
    );
    assert_eq!(
        arvore("lista real notas <- [7,5; 8,75; 9,25]"),
        "(declara lista real notas [7,5; 8,75; 9,25])"
    );
    assert_eq!(arvore("lista texto nomes"), "(declara lista texto nomes)");
    assert_eq!(
        arvore("lista inteiro numeros <- criarNumeros()"),
        "(declara lista inteiro numeros criarNumeros())"
    );
}

#[test]
fn lista_declarada_em_varias_linhas() {
    let fonte = "lista texto alunos <- [\n    \"Ana\";\n    \"Bruno\"\n]\nmostre alunos";
    assert_eq!(
        arvore(fonte),
        "(declara lista texto alunos [\"Ana\"; \"Bruno\"])\n(mostre alunos)"
    );
}

// ----------------------------------------------------------------------
// Atribuições
// ----------------------------------------------------------------------

#[test]
fn atribuicao_simples() {
    assert_eq!(arvore("idade <- 17"), "(atribui idade 17)");
    assert_eq!(
        arvore("contador <- contador + 1"),
        "(atribui contador (+ contador 1))"
    );
}

#[test]
fn atribuicao_em_posicao_de_lista() {
    assert_eq!(arvore("numeros[2] <- 99"), "(atribui numeros[2] 99)");
    assert_eq!(
        arvore("numeros[i + 1] <- numeros[i] * 2"),
        "(atribui numeros[(+ i 1)] (* numeros[i] 2))"
    );
}

// ----------------------------------------------------------------------
// mostre e chamadas
// ----------------------------------------------------------------------

#[test]
fn mostre() {
    assert_eq!(arvore("mostre \"Olá, mundo!\""), "(mostre \"Olá, mundo!\")");
    assert_eq!(arvore("mostre 8,5"), "(mostre 8,5)");
    assert_eq!(arvore("mostre nao a"), "(mostre (nao a))");
    assert_eq!(
        arvore("mostre \"Aluno: {nome} | Média: {media}\""),
        "(mostre \"Aluno: {nome} | Média: {media}\")"
    );
}

#[test]
fn chamada_de_rotina_como_instrucao() {
    assert_eq!(
        arvore("mostrarAluno(\"Ana\"; 16; 8,5)"),
        "(chama mostrarAluno \"Ana\" 16 8,5)"
    );
    assert_eq!(arvore("testar()"), "(chama testar)");
    assert_eq!(
        arvore("mostrarResultado(\n    nome;\n    media\n)"),
        "(chama mostrarResultado nome media)"
    );
}

// ----------------------------------------------------------------------
// Estrutura do programa
// ----------------------------------------------------------------------

#[test]
fn linhas_vazias_e_comentarios() {
    let fonte = "\n\n// início\ninteiro a <- 1\n\n\n// meio\nmostre a // fim\n\n";
    assert_eq!(arvore(fonte), "(declara inteiro a 1)\n(mostre a)");
}

#[test]
fn programa_vazio() {
    assert_eq!(arvore(""), "");
    assert_eq!(arvore("// só comentário\n"), "");
}

#[test]
fn duas_instrucoes_na_mesma_linha() {
    let e = erro("inteiro a <- 1 mostre a");
    assert_eq!((e.linha, e.coluna), (1, 16));
    assert!(e.mensagem.contains("própria linha"), "{}", e.mensagem);
}

#[test]
fn chave_sem_abertura() {
    let e = erro("mostre 1\n}");
    assert_eq!((e.linha, e.coluna), (2, 1));
    assert!(e.mensagem.contains("não tem uma chave {"), "{}", e.mensagem);
}

#[test]
fn posicoes_dos_comandos() {
    let p = analisar("inteiro a <- 1\n  mostre a\nnumeros[1] <- 2").unwrap();
    assert_eq!(
        p.comandos[0].posicao,
        Posicao {
            linha: 1,
            coluna: 1
        }
    );
    assert_eq!(
        p.comandos[1].posicao,
        Posicao {
            linha: 2,
            coluna: 3
        }
    );
    assert_eq!(
        p.comandos[2].posicao,
        Posicao {
            linha: 3,
            coluna: 1
        }
    );
}

// ----------------------------------------------------------------------
// Erros didáticos
// ----------------------------------------------------------------------

#[test]
fn igual_no_lugar_de_atribuicao() {
    let e = erro("idade = 17");
    assert_eq!(e.coluna, 7);
    assert!(e.mensagem.contains("use <- em vez de ="), "{}", e.mensagem);

    let e = erro("inteiro idade = 17");
    assert_eq!(e.coluna, 15);
    assert!(e.mensagem.contains("use <- em vez de ="), "{}", e.mensagem);
}

#[test]
fn nome_sozinho() {
    let e = erro("idade");
    assert!(e.mensagem.contains("mostre idade"), "{}", e.mensagem);
}

#[test]
fn posicao_de_lista_sem_atribuicao() {
    let e = erro("numeros[2]");
    assert!(e.mensagem.contains("mostre numeros[1]"), "{}", e.mensagem);
}

#[test]
fn mostre_sem_valor() {
    let e = erro("mostre");
    assert!(e.mensagem.contains("Depois de mostre"), "{}", e.mensagem);
}

#[test]
fn declaracao_sem_nome() {
    let e = erro("inteiro <- 5");
    assert_eq!(e.coluna, 9);
    assert!(
        e.mensagem.contains("nome da variável depois de inteiro"),
        "{}",
        e.mensagem
    );
}

#[test]
fn palavra_reservada_como_nome() {
    let e = erro("inteiro de <- 1");
    assert!(
        e.mensagem.contains("de é uma palavra reservada"),
        "{}",
        e.mensagem
    );

    let e = erro("logico contrario <- verdadeiro");
    assert!(
        e.mensagem.contains("contrario é uma palavra reservada"),
        "{}",
        e.mensagem
    );
}

#[test]
fn lista_sem_tipo() {
    let e = erro("lista numeros <- [1; 2]");
    assert_eq!(e.coluna, 7);
    assert!(
        e.mensagem.contains("lista inteiro numeros?"),
        "{}",
        e.mensagem
    );
}

#[test]
fn lista_de_listas() {
    let e = erro("lista lista inteiro matriz");
    assert!(
        e.mensagem.contains("listas dentro de listas"),
        "{}",
        e.mensagem
    );
}

#[test]
fn senao_nao_existe() {
    let e = erro("senao {\n}");
    assert!(e.mensagem.contains("caso contrario"), "{}", e.mensagem);
    let e = erro("senão {\n}");
    assert!(e.mensagem.contains("caso contrario"), "{}", e.mensagem);
}

#[test]
fn tipos_de_outras_linguagens() {
    let e = erro("int idade <- 16");
    assert!(e.mensagem.contains("se escreve inteiro"), "{}", e.mensagem);
    let e = erro("string nome <- \"Ana\"");
    assert!(e.mensagem.contains("se escreve texto"), "{}", e.mensagem);
}

#[test]
fn caso_sem_se() {
    let e = erro("caso contrario {\n}");
    assert!(
        e.mensagem.contains("logo depois do bloco de um se"),
        "{}",
        e.mensagem
    );
}

#[test]
fn comando_desconhecido() {
    let e = erro("10 + 2");
    assert!(
        e.mensagem
            .contains("Não entendi o comando iniciado por o número 10"),
        "{}",
        e.mensagem
    );
}

// ----------------------------------------------------------------------
// Programa completo (parte do exemplo integrado que já é suportada)
// ----------------------------------------------------------------------

#[test]
fn programa_com_varias_instrucoes() {
    let fonte = r#"texto aluno <- "Ana"
real nota1 <- 7,5
real nota2 <- 8,75

real media <- calcularMedia(nota1; nota2)

lista real notas <- [nota1; nota2; media]

mostre "Aluno: {aluno}"
mostre "Média: {media}"
mostre notas
"#;
    assert_eq!(
        arvore(fonte),
        "(declara texto aluno \"Ana\")\n\
         (declara real nota1 7,5)\n\
         (declara real nota2 8,75)\n\
         (declara real media calcularMedia(nota1; nota2))\n\
         (declara lista real notas [nota1; nota2; media])\n\
         (mostre \"Aluno: {aluno}\")\n\
         (mostre \"Média: {media}\")\n\
         (mostre notas)"
    );
}
