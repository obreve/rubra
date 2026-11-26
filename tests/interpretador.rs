//! Testes do interpretador.

use rubra::rodar;

/// Executa e devolve as linhas da saída; falha se houver erro.
fn saida(fonte: &str) -> Vec<String> {
    let r = rodar(fonte, "");
    if let Some(e) = &r.erro {
        panic!("erro inesperado:\n{e}\n\nsaída até o erro:\n{}", r.saida);
    }
    r.linhas().iter().map(|s| s.to_string()).collect()
}

/// Executa com entrada digitada; devolve (saída, erro).
fn com_entrada(fonte: &str, entrada: &str) -> (String, Option<String>) {
    let r = rodar(fonte, entrada);
    (r.saida, r.erro)
}

/// Executa esperando erro; devolve a mensagem formatada.
fn erro(fonte: &str) -> String {
    let r = rodar(fonte, "");
    r.erro
        .unwrap_or_else(|| panic!("era esperado um erro, mas a saída foi:\n{}", r.saida))
}

fn contem(texto: &str, trecho: &str) {
    assert!(
        texto.contains(trecho),
        "esperava encontrar {trecho:?} em:\n{texto}"
    );
}

// ======================================================================
// Saída, tipos e números brasileiros
// ======================================================================

#[test]
fn mostre_dos_quatro_tipos() {
    assert_eq!(
        saida("mostre \"Olá, mundo!\"\nmostre 10\nmostre 8,5\nmostre verdadeiro\nmostre falso"),
        ["Olá, mundo!", "10", "8,5", "verdadeiro", "falso"]
    );
}

#[test]
fn reais_usam_virgula_na_saida() {
    assert_eq!(
        saida("real a <- 8,125\nmostre a\nreal b <- 5\nmostre b\nmostre 0,1 + 0,2\nmostre -0,0"),
        ["8,125", "5", "0,30000000000000004", "0"]
    );
}

#[test]
fn interpolacao() {
    let fonte = "texto nome <- \"Ana\"\ninteiro idade <- 16\nreal media <- 8,5\n\
                 mostre \"Aluno: {nome} | Idade: {idade} | Média: {media}\"\n\
                 mostre \"{nome} aparece novamente: {nome}\"\n\
                 mostre \"Use {{nome}} para mostrar {nome}.\"";
    assert_eq!(
        saida(fonte),
        [
            "Aluno: Ana | Idade: 16 | Média: 8,5",
            "Ana aparece novamente: Ana",
            "Use {nome} para mostrar Ana."
        ]
    );
}

#[test]
fn interpolacao_de_lista_e_recusada() {
    contem(
        &erro("lista inteiro n <- [1]\nmostre \"{n}\""),
        "apenas variáveis simples, não listas",
    );
}

#[test]
fn concatenacao_com_mais() {
    assert_eq!(
        saida("mostre \"Nota: \" + 8,5\nmostre 1 + \"a\""),
        ["Nota: 8,5", "1a"]
    );
}

#[test]
fn inteiro_vira_real_mas_real_nao_vira_inteiro() {
    assert_eq!(saida("real r <- 5\nr <- r + 1\nmostre r"), ["6"]);
    let e = erro("inteiro x <- 8,5");
    contem(&e, "aceita apenas valores inteiros, mas recebeu real");
}

#[test]
fn tipos_incompativeis() {
    contem(&erro("inteiro x <- \"10\""), "valores inteiros");
    contem(&erro("texto t <- 10"), "aceita apenas textos");
    contem(&erro("logico l <- 1"), "valores lógicos");
    contem(&erro("inteiro x <- 1\nx <- verdadeiro"), "valores inteiros");
}

#[test]
fn variaveis_nao_declaradas_e_sem_valor() {
    let e = erro("mostre inexistente");
    contem(&e, "Erro na linha 1, coluna 8.");
    contem(&e, "não foi declarada");
    contem(&erro("inteiro x\nmostre x"), "ainda não possui um valor");
    contem(&erro("x <- 1"), "não foi declarada");
    contem(&erro("inteiro x <- 1\ninteiro x <- 2"), "já foi declarada");
}

// ======================================================================
// Operadores
// ======================================================================

#[test]
fn aritmetica_e_precedencia() {
    assert_eq!(
        saida("mostre 10 + 2 * 3\nmostre (10 + 2) * 3\nmostre 7 % 3\nmostre -5 + 2"),
        ["16", "36", "1", "-3"]
    );
}

#[test]
fn divisao_sempre_real_e_div_inteira() {
    assert_eq!(
        saida("mostre 7 / 2\nmostre 4 / 2\nmostre 7 div 2\nmostre -7 div 2\nmostre 7 % 2"),
        ["3,5", "2", "3", "-3", "1"]
    );
}

#[test]
fn divisao_em_inteiro_sugere_div() {
    let e = erro("inteiro metade <- 10 / 2");
    contem(&e, "aceita apenas valores inteiros, mas recebeu real");
    contem(&e, "use div");
    assert_eq!(saida("inteiro metade <- 10 div 2\nmostre metade"), ["5"]);
}

#[test]
fn div_so_com_inteiros() {
    contem(&erro("mostre 7,5 div 2"), "só pode ser usado com inteiros");
}

#[test]
fn divisao_e_resto_por_zero() {
    let e = erro("inteiro a <- 10\ninteiro b <- 0\nmostre a / b");
    contem(&e, "Erro na linha 3, coluna 10.");
    contem(&e, "3 | mostre a / b");
    contem(&e, "dividir por zero");
    contem(&erro("mostre 10 div 0"), "dividir por zero");
    contem(&erro("mostre 10 % 0"), "resto da divisão por zero");
}

#[test]
fn estouro_de_inteiro() {
    contem(
        &erro("inteiro x <- 9223372036854775807\nmostre x + 1"),
        "grande demais para um inteiro",
    );
}

#[test]
fn comparacoes() {
    assert_eq!(
        saida(
            "mostre 3 > 2\nmostre 2 >= 3\nmostre 2 = 2,0\nmostre \"a\" = \"a\"\nmostre \"a\" != \"b\""
        ),
        [
            "verdadeiro",
            "falso",
            "verdadeiro",
            "verdadeiro",
            "verdadeiro"
        ]
    );
}

#[test]
fn comparar_tipos_diferentes_e_erro() {
    contem(
        &erro("mostre \"10\" = 10"),
        "Não é possível comparar texto com inteiro",
    );
    contem(&erro("mostre \"a\" > \"b\""), "só pode comparar números");
}

#[test]
fn logicos_com_curto_circuito() {
    // Se "e" não tivesse curto-circuito, 1 / 0 daria erro.
    assert_eq!(
        saida("mostre falso e 1 / 0 > 1\nmostre verdadeiro ou 1 / 0 > 1\nmostre nao falso"),
        ["falso", "verdadeiro", "verdadeiro"]
    );
}

#[test]
fn nao_vale_para_a_comparacao_inteira() {
    assert_eq!(
        saida("inteiro idade <- 20\nmostre nao idade > 18"),
        ["falso"]
    );
}

#[test]
fn condicao_precisa_ser_logica() {
    let e = erro("se 10 {\n    mostre \"teste\"\n}");
    contem(&e, "Erro na linha 1, coluna 4.");
    contem(&e, "verdadeiro ou falso");
}

// ======================================================================
// Condições e laços
// ======================================================================

#[test]
fn se_caso_caso_contrario() {
    let programa = |media: &str| {
        format!(
            "real media <- {media}\nse media >= 7 {{\n    mostre \"Aprovado\"\n}}\n\
             caso media >= 5 {{\n    mostre \"Recuperação\"\n}}\ncaso contrario {{\n    mostre \"Reprovado\"\n}}"
        )
    };
    assert_eq!(saida(&programa("8,5")), ["Aprovado"]);
    assert_eq!(saida(&programa("6,5")), ["Recuperação"]);
    assert_eq!(saida(&programa("3")), ["Reprovado"]);
}

#[test]
fn contando_crescente() {
    assert_eq!(
        saida("contando i de 1 ate 3 {\n    mostre i\n}"),
        ["1", "2", "3"]
    );
}

#[test]
fn contando_decrescendo() {
    assert_eq!(
        saida("contando i de 3 ate 1 decrescendo {\n    mostre i\n}"),
        ["3", "2", "1"]
    );
}

#[test]
fn contando_com_lista_vazia_nao_executa() {
    // Com a direção automática, isto rodaria com i = 1 e i = 0.
    assert!(
        saida("lista inteiro vazia\ncontando i de 1 ate tamanho(vazia) {\n    mostre i\n}")
            .is_empty()
    );
    assert!(saida("contando i de 3 ate 1 {\n    mostre i\n}").is_empty());
    assert!(saida("contando i de 1 ate 3 decrescendo {\n    mostre i\n}").is_empty());
}

#[test]
fn contando_exige_inteiros() {
    contem(
        &erro("contando i de 1 ate 2,5 {\n}"),
        "valor final de \"contando\" precisa ser inteiro",
    );
    contem(
        &erro("inteiro i <- 0\ncontando i de 1 ate 2 {\n}"),
        "já existe neste contexto",
    );
}

#[test]
fn enquanto_e_repita() {
    assert_eq!(
        saida("inteiro c <- 1\nenquanto c <= 3 {\n    mostre c\n    c <- c + 1\n}"),
        ["1", "2", "3"]
    );
    // repita executa pelo menos uma vez.
    assert_eq!(
        saida("inteiro n <- 10\nrepita {\n    mostre n\n    n <- n + 1\n} ate que n > 5"),
        ["10"]
    );
}

#[test]
fn ate_que_enxerga_variaveis_do_bloco() {
    assert_eq!(
        saida(
            "inteiro n <- 0\nrepita {\n    n <- n + 1\n    logico fim <- n >= 2\n} ate que fim\nmostre n"
        ),
        ["2"]
    );
}

#[test]
fn laco_infinito_para_com_mensagem() {
    contem(&erro("enquanto verdadeiro {\n}"), "executou vezes demais");
    contem(&erro("repita {\n} ate que falso"), "executou vezes demais");
}

#[test]
fn cada_bloco_tem_seu_escopo() {
    // Sem escopo de bloco, a segunda volta do laço daria "já foi declarada".
    assert_eq!(
        saida("contando i de 1 ate 2 {\n    inteiro dobro <- i * 2\n    mostre dobro\n}"),
        ["2", "4"]
    );
    contem(
        &erro("se verdadeiro {\n    inteiro x <- 1\n}\nmostre x"),
        "não foi declarada",
    );
    // Variáveis de fora continuam acessíveis e alteráveis dentro do bloco.
    assert_eq!(
        saida("inteiro x <- 1\nse verdadeiro {\n    x <- 2\n}\nmostre x"),
        ["2"]
    );
}

// ======================================================================
// Listas
// ======================================================================

#[test]
fn listas_basicas() {
    assert_eq!(
        saida(
            "lista inteiro n <- [10; 20; 30]\nmostre n[1]\nn[2] <- 99\nmostre n\nmostre tamanho(n)"
        ),
        ["10", "[10; 99; 30]", "3"]
    );
    assert_eq!(
        saida("lista texto nomes <- [\"Ana\"; \"Bruno\"]\nmostre nomes"),
        ["[\"Ana\"; \"Bruno\"]"]
    );
    assert_eq!(
        saida("lista real notas <- [7,5; 8,75; 9]\nmostre notas"),
        ["[7,5; 8,75; 9]"]
    );
}

#[test]
fn adicione_insira_remova() {
    let fonte = "lista texto nomes <- [\"Ana\"; \"Carlos\"]\n\
                 adicione \"Diana\" em nomes\n\
                 insira \"Bruno\" na posicao 2 de nomes\n\
                 insira \"Zé\" na posição 5 de nomes\n\
                 remova nomes[1]\n\
                 mostre nomes";
    assert_eq!(saida(fonte), ["[\"Bruno\"; \"Carlos\"; \"Diana\"; \"Zé\"]"]);
}

#[test]
fn posicoes_invalidas() {
    contem(
        &erro("lista inteiro n <- [1; 2; 3]\nmostre n[0]"),
        "posição 0 não existe",
    );
    contem(
        &erro("lista inteiro n <- [1; 2; 3]\nmostre n[0]"),
        "começam em 1",
    );
    contem(
        &erro("lista inteiro n <- [1; 2; 3]\nmostre n[4]"),
        "1 até 3",
    );
    contem(&erro("lista inteiro n\nmostre n[1]"), "está vazia");
    contem(
        &erro("lista inteiro n <- [1]\ninsira 5 na posicao 3 de n"),
        "de 1 até 2",
    );
    contem(
        &erro("lista inteiro n <- [1]\nmostre n[1,5]"),
        "precisa ser um número inteiro",
    );
}

#[test]
fn tipos_de_listas() {
    contem(
        &erro("lista inteiro n <- [1; \"dois\"]"),
        "A posição 2 de \"n\" aceita apenas valores inteiros",
    );
    contem(
        &erro("lista texto t\nlista inteiro n <- t"),
        "não pode receber uma lista texto",
    );
    assert_eq!(
        saida("lista inteiro i <- [1; 2]\nlista real r <- i\nmostre r"),
        ["[1; 2]"]
    );
    contem(&erro("lista inteiro n <- [[1]]"), "Listas dentro de listas");
    contem(
        &erro("lista inteiro n <- [1]\nadicione \"x\" em n"),
        "valores inteiros",
    );
}

#[test]
fn listas_sao_copiadas() {
    assert_eq!(
        saida("lista inteiro a <- [1; 2]\nlista inteiro b <- a\nb[1] <- 99\nmostre a\nmostre b"),
        ["[1; 2]", "[99; 2]"]
    );
}

#[test]
fn para_cada() {
    assert_eq!(
        saida(
            "lista texto alunos <- [\"Ana\"; \"Bruno\"]\npara cada aluno em alunos {\n    mostre \"Aluno: {aluno}\"\n}"
        ),
        ["Aluno: Ana", "Aluno: Bruno"]
    );
    // Os itens são lidos no início: adicionar dentro do laço não muda a repetição.
    assert_eq!(
        saida(
            "lista inteiro n <- [1; 2]\npara cada x em n {\n    adicione x * 10 em n\n}\nmostre n"
        ),
        ["[1; 2; 10; 20]"]
    );
    contem(
        &erro("inteiro numero <- 10\npara cada item em numero {\n}"),
        "requer uma lista",
    );
    contem(&erro("para cada x em [] {\n}"), "lista vazia");
}

// ======================================================================
// Rotinas e funções
// ======================================================================

#[test]
fn rotinas_e_funcoes() {
    let fonte = "rotina mostrarAluno requer (texto nome; inteiro idade; real media) {\n\
                     mostre \"{nome} | {idade} anos | Média {media}\"\n\
                 }\n\
                 funcao somar requer (real a; real b) resulta em real {\n\
                     devolva a + b\n\
                 }\n\
                 mostrarAluno(\"Ana\"; 16; 8,5)\n\
                 mostre somar(10,5; 20,75)";
    assert_eq!(saida(fonte), ["Ana | 16 anos | Média 8,5", "31,25"]);
}

#[test]
fn funcao_pode_ser_usada_antes_da_declaracao() {
    assert_eq!(
        saida(
            "mostre dobro(4)\nfuncao dobro requer (inteiro n) resulta em inteiro {\n    devolva n * 2\n}"
        ),
        ["8"]
    );
}

#[test]
fn recursividade() {
    let fonte = "funcao fatorial requer (inteiro n) resulta em inteiro {\n\
                     se n <= 1 {\n        devolva 1\n    }\n\
                     devolva n * fatorial(n - 1)\n\
                 }\n\
                 mostre fatorial(5)\n\
                 mostre fatorial(20)";
    assert_eq!(saida(fonte), ["120", "2432902008176640000"]);
}

#[test]
fn recursao_profunda_funciona() {
    let fonte = "funcao soma requer (inteiro n) resulta em inteiro {\n\
                     se n = 0 {\n        devolva 0\n    }\n\
                     devolva n + soma(n - 1)\n\
                 }\n\
                 mostre soma(4000)";
    assert_eq!(saida(fonte), ["8002000"]);
}

#[test]
fn recursao_infinita_para_com_mensagem() {
    let e = erro(
        "funcao f requer (inteiro n) resulta em inteiro {\n    devolva f(n + 1)\n}\nmostre f(1)",
    );
    contem(&e, "condição de parada");
}

#[test]
fn escopo_local_e_global() {
    let fonte = "inteiro valor <- 10\n\
                 rotina testar {\n    inteiro valor <- 99\n    mostre \"Dentro: {valor}\"\n}\n\
                 testar()\n\
                 mostre \"Fora: {valor}\"";
    assert_eq!(saida(fonte), ["Dentro: 99", "Fora: 10"]);
    // Globais podem ser alteradas por rotinas.
    assert_eq!(
        saida("inteiro g <- 1\nrotina muda {\n    g <- 99\n}\nmuda()\nmostre g"),
        ["99"]
    );
    // Locais de quem chama não são visíveis.
    let e = erro(
        "rotina r {\n    mostre local\n}\nrotina principal {\n    inteiro local <- 1\n    r()\n}\nprincipal()",
    );
    contem(&e, "não foi declarada");
}

#[test]
fn parametros_sao_copias() {
    assert_eq!(
        saida(
            "rotina muda requer (lista v) {\n    v[1] <- 99\n}\nlista inteiro n <- [1; 2]\nmuda(n)\nmostre n"
        ),
        ["[1; 2]"]
    );
}

#[test]
fn altera_devolve_o_valor_para_a_variavel() {
    let fonte = "rotina trocar requer (altera inteiro a; altera inteiro b) {\n\
                     inteiro t <- a\n    a <- b\n    b <- t\n\
                 }\n\
                 rotina dobrarTodos requer (altera lista v) {\n\
                     contando i de 1 ate tamanho(v) {\n        v[i] <- v[i] * 2\n    }\n\
                 }\n\
                 inteiro x <- 1\ninteiro y <- 2\ntrocar(x; y)\nmostre \"x={x} y={y}\"\n\
                 lista inteiro n <- [1; 2; 3]\ndobrarTodos(n)\nmostre n";
    assert_eq!(saida(fonte), ["x=2 y=1", "[2; 4; 6]"]);
}

#[test]
fn altera_exige_variavel_do_mesmo_tipo() {
    let base = "rotina inc requer (altera inteiro a) {\n    a <- a + 1\n}\n";
    contem(
        &erro(&format!("{base}inc(5)")),
        "precisa receber o nome de uma variável",
    );
    contem(
        &erro(&format!("{base}real r <- 1\ninc(r)")),
        "os tipos precisam ser iguais",
    );
}

#[test]
fn devolva_sozinho_encerra_rotina() {
    let fonte = "rotina verificar requer (inteiro n) {\n\
                     se n < 0 {\n        mostre \"negativo\"\n        devolva\n    }\n\
                     mostre \"ok\"\n\
                 }\n\
                 verificar(-1)\nverificar(1)";
    assert_eq!(saida(fonte), ["negativo", "ok"]);
}

#[test]
fn devolva_dentro_de_lacos() {
    let fonte = "funcao primeiroPar requer (lista v) resulta em inteiro {\n\
                     para cada x em v {\n        se x % 2 = 0 {\n            devolva x\n        }\n    }\n\
                     devolva -1\n\
                 }\n\
                 lista inteiro n <- [3; 5; 8; 10]\nmostre primeiroPar(n)";
    assert_eq!(saida(fonte), ["8"]);
}

#[test]
fn erros_de_chamada() {
    let f = "funcao f requer (inteiro a; inteiro b) resulta em inteiro {\n    devolva a + b\n}\n";
    contem(&erro(&format!("{f}mostre f(1)")), "requer 2 parâmetro");
    contem(&erro(&format!("{f}f(1; 2)")), "é uma função");
    contem(&erro("rotina r {\n}\nmostre r()"), "é uma rotina");
    contem(&erro("mostre g(1)"), "não foi encontrada");
    contem(&erro("tamanho(1)"), "é uma função");
    contem(
        &erro("mostre tamanho(1)"),
        "só pode ser usada com uma lista",
    );
    contem(
        &erro("lista inteiro a\nlista inteiro b\nmostre tamanho(a; b)"),
        "exatamente uma lista",
    );
}

#[test]
fn erros_de_retorno() {
    contem(
        &erro("funcao f resulta em inteiro {\n    devolva \"x\"\n}\nmostre f()"),
        "deve resultar em inteiro",
    );
    contem(
        &erro(
            "funcao f resulta em inteiro {\n    se falso {\n        devolva 1\n    }\n}\nmostre f()",
        ),
        "terminou sem devolver um valor",
    );
    let e = erro(
        "funcao criar resulta em lista inteiro {\n    devolva [10; \"vinte\"; 30]\n}\nmostre criar()",
    );
    contem(&e, "lista inteiro");
    contem(&e, "posição 2");
}

#[test]
fn funcao_que_retorna_lista() {
    let fonte = "funcao criarNumeros resulta em lista inteiro {\n    devolva [10; 20; 30]\n}\n\
                 lista inteiro numeros <- criarNumeros()\nmostre numeros\n\
                 para cada n em criarNumeros() {\n    mostre n\n}";
    assert_eq!(saida(fonte), ["[10; 20; 30]", "10", "20", "30"]);
}

#[test]
fn lista_vazia_literal_como_argumento() {
    contem(
        &erro("rotina r requer (lista v) {\n}\nr([])"),
        "Não é possível determinar o tipo",
    );
}

#[test]
fn nomes_repetidos_de_subprogramas() {
    contem(
        &erro("rotina r {\n}\nrotina r {\n}"),
        "Já existe uma rotina chamada \"r\"",
    );
    contem(
        &erro("rotina r {\n}\ninteiro r <- 1"),
        "já pertence a uma rotina ou função",
    );
}

// ======================================================================
// Entrada com pergunte
// ======================================================================

#[test]
fn pergunte_dos_quatro_tipos() {
    let fonte = "texto nome <- pergunte \"Nome:\"\ninteiro idade <- pergunte \"Idade:\"\n\
                 real media <- pergunte \"Média:\"\nlogico ativo <- pergunte \"Está ativo?\"\n\
                 mostre \"{nome} | {idade} | {media} | {ativo}\"";
    let (saida, erro) = com_entrada(fonte, "Márcio\n16\n8,5\nsim\n");
    assert_eq!(erro, None);
    assert_eq!(
        saida,
        "Nome: Idade: Média: Está ativo? Márcio | 16 | 8,5 | verdadeiro\n"
    );
}

#[test]
fn pergunte_logico_aceita_nao_com_e_sem_acento() {
    for resposta in ["não", "nao", "NÃO", "falso"] {
        let (saida, erro) = com_entrada(
            "logico l <- pergunte \"?\"\nmostre l",
            &format!("{resposta}\n"),
        );
        assert_eq!(erro, None, "{resposta}");
        assert!(saida.ends_with("falso\n"), "{resposta}: {saida}");
    }
}

#[test]
fn pergunte_com_resposta_invalida() {
    let (_, e) = com_entrada("inteiro i <- pergunte \"?\"", "abc\n");
    contem(&e.unwrap(), "esperado um número inteiro");
    let (_, e) = com_entrada("real r <- pergunte \"?\"", "8.5\n");
    let e = e.unwrap();
    contem(&e, "vírgula como separador decimal");
    contem(&e, "Exemplo: 8,5");
    let (_, e) = com_entrada("logico l <- pergunte \"?\"", "talvez\n");
    contem(&e.unwrap(), "esperado um valor lógico");
}

#[test]
fn pergunte_sem_entrada() {
    let (_, e) = com_entrada("texto t <- pergunte \"?\"", "");
    contem(&e.unwrap(), "A entrada terminou");
}

#[test]
fn pergunte_com_interpolacao_e_em_atribuicao() {
    let (saida, erro) = com_entrada(
        "texto nome <- \"Ana\"\ninteiro n\nn <- pergunte \"{nome}, quantos anos?\"\nmostre n + 1",
        "16\n",
    );
    assert_eq!(erro, None);
    assert_eq!(saida, "Ana, quantos anos? 17\n");
}

// ======================================================================
// Programa completo (exemplo integrado do manual)
// ======================================================================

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
    assert_eq!(
        saida(fonte),
        [
            "Aluno: Ana",
            "Média: 8,125",
            "[7,5; 8,75; 8,125]",
            "Aprovado"
        ]
    );
}

#[test]
fn erros_de_sintaxe_tem_titulo_proprio() {
    let e = erro("inteiro x <- (1 + 2");
    assert!(e.starts_with("Erro de sintaxe na linha 1"), "{e}");
}
