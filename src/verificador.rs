//! Verificador: encontra erros de nomes e de tipos antes de executar.
//!
//! Roda depois do parser, no `rubra --verificar` e antes de toda execução. Assim o aluno vê,
//! por exemplo, `inteiro x <- "texto"` antes de digitar as respostas de um `pergunte`.
//!
//! As mensagens e posições são as mesmas do interpretador. O verificador é conservador:
//! quando um tipo só é conhecido durante a execução (itens de um parâmetro `lista`),
//! ele não acusa nada e deixa a conferência para o interpretador.

use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::{
    Comando, Expressao, OperadorBinario, OperadorUnario, Posicao, Programa, Subprograma,
    TipoComando, TipoDado, TipoExpressao, TipoParametro, TipoRetorno,
};
use crate::diagnostico::Diagnostico;
use crate::interpretador::mensagem_conversao;
use crate::token::ParteTexto;

type Resultado<T> = Result<T, Diagnostico>;

fn erro(pos: Posicao, mensagem: impl Into<String>) -> Diagnostico {
    Diagnostico::novo(pos.linha, pos.coluna, mensagem)
}

/// Tipo conhecido antes de executar.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Tipo {
    Escalar(TipoDado),
    /// Lista; `None` quando o tipo dos itens só é conhecido na execução.
    Lista(Option<TipoDado>),
    /// Não dá para saber antes de executar.
    Desconhecido,
}

impl Tipo {
    fn nome(self) -> String {
        match self {
            Tipo::Escalar(t) => t.nome().to_string(),
            Tipo::Lista(Some(t)) => format!("lista {}", t.nome()),
            Tipo::Lista(None) => "lista".to_string(),
            Tipo::Desconhecido => "valor".to_string(),
        }
    }

    fn numerico(self) -> Option<bool> {
        match self {
            Tipo::Escalar(TipoDado::Inteiro | TipoDado::Real) => Some(true),
            Tipo::Desconhecido => None,
            _ => Some(false),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Simbolo {
    /// `None`: elemento de lista genérica, tipo conhecido só na execução.
    Variavel(Option<TipoDado>),
    Lista(Option<TipoDado>),
}

impl Simbolo {
    fn tipo(self) -> Tipo {
        match self {
            Simbolo::Variavel(Some(t)) => Tipo::Escalar(t),
            Simbolo::Variavel(None) => Tipo::Desconhecido,
            Simbolo::Lista(t) => Tipo::Lista(t),
        }
    }
}

pub struct Verificador {
    /// Escopos do quadro atual (programa principal ou corpo de rotina/função).
    escopos: Vec<HashMap<String, Simbolo>>,
    /// Variáveis e listas declaradas diretamente no programa principal.
    globais: HashMap<String, Simbolo>,
    dentro_de_subprograma: bool,
    subprogramas: HashMap<String, Rc<Subprograma>>,
    atual: Option<Rc<Subprograma>>,
}

/// Verifica o programa. Devolve o primeiro erro encontrado.
pub fn verificar(programa: &Programa) -> Resultado<()> {
    let mut v = Verificador {
        escopos: vec![HashMap::new()],
        globais: HashMap::new(),
        dentro_de_subprograma: false,
        subprogramas: HashMap::new(),
        atual: None,
    };

    for comando in &programa.comandos {
        match &comando.tipo {
            TipoComando::Subprograma(s) => {
                if let Some(anterior) = v.subprogramas.get(&s.nome) {
                    return Err(erro(
                        s.posicao,
                        format!(
                            "Já existe uma {} chamada \"{}\" (linha {}). Não foi possível declarar a {}.",
                            anterior.categoria(),
                            s.nome,
                            anterior.posicao.linha,
                            s.categoria()
                        ),
                    ));
                }
                v.subprogramas.insert(s.nome.clone(), Rc::clone(s));
            }
            TipoComando::DeclaracaoVariavel {
                tipo_dado, nome, ..
            } => {
                v.globais
                    .insert(nome.clone(), Simbolo::Variavel(Some(*tipo_dado)));
            }
            TipoComando::DeclaracaoLista {
                tipo_elemento,
                nome,
                ..
            } => {
                v.globais
                    .insert(nome.clone(), Simbolo::Lista(Some(*tipo_elemento)));
            }
            _ => {}
        }
    }

    // Programa principal, na ordem do arquivo.
    for comando in &programa.comandos {
        if !matches!(comando.tipo, TipoComando::Subprograma(_)) {
            v.comando(comando)?;
        }
    }

    // Corpos das rotinas e funções.
    for comando in &programa.comandos {
        if let TipoComando::Subprograma(s) = &comando.tipo {
            v.subprograma(s)?;
        }
    }
    Ok(())
}

impl Verificador {
    // ------------------------------------------------------------------
    // Nomes
    // ------------------------------------------------------------------

    fn encontrar(&self, nome: &str) -> Option<Simbolo> {
        for escopo in self.escopos.iter().rev() {
            if let Some(s) = escopo.get(nome) {
                return Some(*s);
            }
        }
        if self.dentro_de_subprograma {
            return self.globais.get(nome).copied();
        }
        None
    }

    fn existe_no_quadro(&self, nome: &str) -> bool {
        self.escopos.iter().any(|e| e.contains_key(nome))
    }

    fn declarar(&mut self, nome: &str, simbolo: Simbolo, pos: Posicao) -> Resultado<()> {
        if self.existe_no_quadro(nome) {
            return Err(erro(
                pos,
                format!("A variável \"{nome}\" já foi declarada neste contexto."),
            ));
        }
        if self.subprogramas.contains_key(nome) {
            return Err(erro(
                pos,
                format!(
                    "O nome \"{nome}\" já pertence a uma rotina ou função. Escolha outro nome para a variável."
                ),
            ));
        }
        self.escopos
            .last_mut()
            .expect("escopo")
            .insert(nome.to_string(), simbolo);
        Ok(())
    }

    fn bloco(&mut self, corpo: &[Comando]) -> Resultado<()> {
        self.escopos.push(HashMap::new());
        let r = corpo.iter().try_for_each(|c| self.comando(c));
        self.escopos.pop();
        r
    }

    fn tipo_da_lista(&self, nome: &str, pos: Posicao) -> Resultado<Option<TipoDado>> {
        match self.encontrar(nome) {
            Some(Simbolo::Lista(t)) => Ok(t),
            Some(Simbolo::Variavel(_)) => Err(erro(pos, format!("\"{nome}\" não é uma lista."))),
            None => Err(erro(pos, format!("A lista \"{nome}\" não foi declarada."))),
        }
    }

    fn subprograma(&mut self, s: &Rc<Subprograma>) -> Resultado<()> {
        let mut escopo = HashMap::new();
        for p in &s.parametros {
            let simbolo = match p.tipo {
                TipoParametro::Escalar(t) => Simbolo::Variavel(Some(t)),
                TipoParametro::Lista => Simbolo::Lista(None),
            };
            escopo.insert(p.nome.clone(), simbolo);
        }
        let escopos_anteriores = std::mem::replace(&mut self.escopos, vec![escopo]);
        self.dentro_de_subprograma = true;
        self.atual = Some(Rc::clone(s));
        let r = s.corpo.iter().try_for_each(|c| self.comando(c));
        self.atual = None;
        self.dentro_de_subprograma = false;
        self.escopos = escopos_anteriores;
        r
    }

    // ------------------------------------------------------------------
    // Comandos
    // ------------------------------------------------------------------

    fn comando(&mut self, comando: &Comando) -> Resultado<()> {
        let pos = comando.posicao;
        match &comando.tipo {
            TipoComando::DeclaracaoVariavel {
                tipo_dado,
                nome,
                valor,
            } => {
                if let Some(expr) = valor {
                    let t = self.expressao_como(expr, Some(*tipo_dado))?;
                    compativel(t, *tipo_dado, &format!("\"{nome}\""), expr.posicao)?;
                }
                self.declarar(nome, Simbolo::Variavel(Some(*tipo_dado)), pos)?;
            }

            TipoComando::DeclaracaoLista {
                tipo_elemento,
                nome,
                valor,
            } => {
                if let Some(expr) = valor {
                    self.valor_de_lista(expr, *tipo_elemento, nome)?;
                }
                self.declarar(nome, Simbolo::Lista(Some(*tipo_elemento)), pos)?;
            }

            TipoComando::Atribuicao { nome, valor } => match self.encontrar(nome) {
                Some(Simbolo::Lista(Some(t))) => self.valor_de_lista(valor, t, nome)?,
                Some(Simbolo::Lista(None)) => {
                    let t = self.expressao(valor)?;
                    if matches!(t, Tipo::Escalar(_)) {
                        return Err(erro(
                            valor.posicao,
                            format!(
                                "A lista \"{nome}\" precisa receber outra lista ou uma sequência entre colchetes, mas recebeu {}.",
                                t.nome()
                            ),
                        ));
                    }
                }
                Some(Simbolo::Variavel(tipo)) => {
                    let t = self.expressao_como(valor, tipo)?;
                    if let Some(tipo) = tipo {
                        compativel(t, tipo, &format!("\"{nome}\""), valor.posicao)?;
                    }
                }
                None => {
                    return Err(erro(
                        pos,
                        format!("A variável \"{nome}\" não foi declarada."),
                    ));
                }
            },

            TipoComando::AtribuicaoLista {
                nome,
                indice,
                valor,
            } => {
                let tipo = self.tipo_da_lista(nome, pos)?;
                self.indice(indice, nome)?;
                let t = self.expressao_como(valor, tipo)?;
                if let Some(tipo) = tipo {
                    compativel(t, tipo, &format!("A posição de \"{nome}\""), valor.posicao)?;
                }
            }

            TipoComando::Adicione { valor, lista } => {
                let tipo = self.tipo_da_lista(lista, pos)?;
                let t = self.expressao_como(valor, tipo)?;
                if let Some(tipo) = tipo {
                    compativel(
                        t,
                        tipo,
                        &format!("O novo elemento de \"{lista}\""),
                        valor.posicao,
                    )?;
                }
            }

            TipoComando::Insira {
                valor,
                posicao,
                lista,
            } => {
                let tipo = self.tipo_da_lista(lista, pos)?;
                let t = self.expressao_como(valor, tipo)?;
                if let Some(tipo) = tipo {
                    compativel(
                        t,
                        tipo,
                        &format!("O novo elemento de \"{lista}\""),
                        valor.posicao,
                    )?;
                }
                self.indice(posicao, lista)?;
            }

            TipoComando::Remova { lista, indice } => {
                self.tipo_da_lista(lista, pos)?;
                self.indice(indice, lista)?;
            }

            TipoComando::Mostre(valor) => {
                self.expressao(valor)?;
            }

            TipoComando::Chamada { nome, argumentos } => {
                if nome == "tamanho" {
                    return Err(erro(
                        pos,
                        "\"tamanho\" é uma função e produz um valor. Use-a em uma expressão, atribuição ou comando \"mostre\".",
                    ));
                }
                let Some(sub) = self.subprogramas.get(nome).cloned() else {
                    return Err(erro(
                        pos,
                        format!("A rotina \"{nome}\" não foi encontrada."),
                    ));
                };
                if sub.eh_funcao() {
                    return Err(erro(
                        pos,
                        format!(
                            "\"{nome}\" é uma função e produz um valor. Use-a em uma expressão, atribuição ou comando \"mostre\". \
                             Exemplo: mostre {nome}(...)"
                        ),
                    ));
                }
                self.argumentos(&sub, argumentos, pos)?;
            }

            TipoComando::Se {
                condicao,
                corpo,
                casos,
            } => {
                self.condicao(condicao)?;
                self.bloco(corpo)?;
                for caso in casos {
                    if let Some(c) = &caso.condicao {
                        self.condicao(c)?;
                    }
                    self.bloco(&caso.corpo)?;
                }
            }

            TipoComando::Contando {
                variavel,
                inicio,
                fim,
                corpo,
                ..
            } => {
                for (expr, qual) in [(inicio, "inicial"), (fim, "final")] {
                    let t = self.expressao(expr)?;
                    if !matches!(t, Tipo::Escalar(TipoDado::Inteiro) | Tipo::Desconhecido) {
                        return Err(erro(
                            expr.posicao,
                            format!(
                                "O valor {qual} de \"contando\" precisa ser inteiro, mas é {}.",
                                t.nome()
                            ),
                        ));
                    }
                }
                if self.existe_no_quadro(variavel) {
                    return Err(erro(
                        pos,
                        format!("O contador \"{variavel}\" já existe neste contexto."),
                    ));
                }
                self.escopos.push(HashMap::from([(
                    variavel.clone(),
                    Simbolo::Variavel(Some(TipoDado::Inteiro)),
                )]));
                let r = self.bloco(corpo);
                self.escopos.pop();
                r?;
            }

            TipoComando::Enquanto { condicao, corpo } => {
                self.condicao(condicao)?;
                self.bloco(corpo)?;
            }

            TipoComando::Repita { corpo, condicao } => {
                // A condição de "ate que" enxerga as variáveis do bloco.
                self.escopos.push(HashMap::new());
                let r = corpo
                    .iter()
                    .try_for_each(|c| self.comando(c))
                    .and_then(|_| self.condicao(condicao));
                self.escopos.pop();
                r?;
            }

            TipoComando::ParaCada {
                variavel,
                origem,
                corpo,
            } => {
                if self.existe_no_quadro(variavel) {
                    return Err(erro(
                        pos,
                        format!(
                            "A variável \"{variavel}\" já existe neste contexto e não pode ser usada em \"para cada\"."
                        ),
                    ));
                }
                let elemento = match self.expressao(origem)? {
                    Tipo::Lista(t) => {
                        if matches!(&origem.tipo, TipoExpressao::Lista(itens) if itens.is_empty()) {
                            return Err(erro(
                                origem.posicao,
                                "Não é possível determinar o tipo de uma lista vazia usada diretamente em \"para cada\". \
                                 Declare a lista antes de percorrê-la.",
                            ));
                        }
                        t
                    }
                    Tipo::Desconhecido => None,
                    outro => {
                        let detalhe = match &origem.tipo {
                            TipoExpressao::Variavel(n) => {
                                format!(", mas \"{n}\" é {}", outro.nome())
                            }
                            _ => String::new(),
                        };
                        return Err(erro(
                            origem.posicao,
                            format!(
                                "A estrutura \"para cada\" requer uma lista após \"em\"{detalhe}."
                            ),
                        ));
                    }
                };
                self.escopos.push(HashMap::from([(
                    variavel.clone(),
                    Simbolo::Variavel(elemento),
                )]));
                let r = self.bloco(corpo);
                self.escopos.pop();
                r?;
            }

            TipoComando::Subprograma(_) => {}

            TipoComando::Devolva(valor) => {
                let (Some(expr), Some(sub)) = (valor, self.atual.clone()) else {
                    return Ok(());
                };
                match sub.retorno {
                    Some(TipoRetorno::Escalar(tipo)) => {
                        let t = self.expressao_como(expr, Some(tipo))?;
                        match t {
                            Tipo::Lista(_) => {
                                return Err(erro(
                                    expr.posicao,
                                    format!(
                                        "A função \"{}\" deve resultar em {}, mas devolveu uma lista.",
                                        sub.nome,
                                        tipo.nome()
                                    ),
                                ));
                            }
                            Tipo::Escalar(t) if !aceita(t, tipo) => {
                                return Err(erro(
                                    expr.posicao,
                                    format!(
                                        "A função \"{}\" deve resultar em {}, mas devolveu {}.",
                                        sub.nome,
                                        tipo.nome(),
                                        t.nome()
                                    ),
                                ));
                            }
                            _ => {}
                        }
                    }
                    Some(TipoRetorno::Lista(tipo)) => {
                        if let TipoExpressao::Lista(elementos) = &expr.tipo {
                            for (i, elemento) in elementos.iter().enumerate() {
                                if let Tipo::Escalar(t) =
                                    self.expressao_como(elemento, Some(tipo))?
                                    && !aceita(t, tipo)
                                {
                                    return Err(erro(
                                        elemento.posicao,
                                        format!(
                                            "A função \"{}\" deve resultar em lista {}, mas o elemento da posição {} é {}.",
                                            sub.nome,
                                            tipo.nome(),
                                            i + 1,
                                            t.nome()
                                        ),
                                    ));
                                }
                            }
                        } else {
                            match self.expressao(expr)? {
                                Tipo::Escalar(t) => {
                                    return Err(erro(
                                        expr.posicao,
                                        format!(
                                            "A função \"{}\" deve resultar em lista {}, mas devolveu {}.",
                                            sub.nome,
                                            tipo.nome(),
                                            t.nome()
                                        ),
                                    ));
                                }
                                Tipo::Lista(Some(origem)) if !aceita(origem, tipo) => {
                                    return Err(erro(
                                        expr.posicao,
                                        format!(
                                            "A função \"{}\" deve resultar em lista {}, mas devolveu uma lista {}.",
                                            sub.nome,
                                            tipo.nome(),
                                            origem.nome()
                                        ),
                                    ));
                                }
                                _ => {}
                            }
                        }
                    }
                    None => {}
                }
            }
        }
        Ok(())
    }

    fn condicao(&mut self, expr: &Expressao) -> Resultado<()> {
        let t = self.expressao(expr)?;
        if !matches!(t, Tipo::Escalar(TipoDado::Logico) | Tipo::Desconhecido) {
            return Err(erro(
                expr.posicao,
                format!(
                    "A condição precisa resultar em verdadeiro ou falso, mas resultou em {}.",
                    t.nome()
                ),
            ));
        }
        Ok(())
    }

    fn indice(&mut self, expr: &Expressao, lista: &str) -> Resultado<()> {
        let t = self.expressao(expr)?;
        if !matches!(t, Tipo::Escalar(TipoDado::Inteiro) | Tipo::Desconhecido) {
            return Err(erro(
                expr.posicao,
                format!(
                    "O índice da lista \"{lista}\" precisa ser um número inteiro, mas é {}.",
                    t.nome()
                ),
            ));
        }
        Ok(())
    }

    /// Valor recebido por uma lista declarada `lista <tipo> nome`.
    fn valor_de_lista(&mut self, expr: &Expressao, tipo: TipoDado, nome: &str) -> Resultado<()> {
        if let TipoExpressao::Lista(elementos) = &expr.tipo {
            for (i, elemento) in elementos.iter().enumerate() {
                let t = self.expressao_como(elemento, Some(tipo))?;
                if matches!(t, Tipo::Lista(_)) {
                    return Err(erro(
                        elemento.posicao,
                        format!(
                            "A lista \"{nome}\" não aceita outra lista dentro dela. Listas dentro de listas não são permitidas."
                        ),
                    ));
                }
                compativel(
                    t,
                    tipo,
                    &format!("A posição {} de \"{nome}\"", i + 1),
                    elemento.posicao,
                )?;
            }
            return Ok(());
        }
        match self.expressao(expr)? {
            Tipo::Lista(Some(origem)) if !aceita(origem, tipo) => Err(erro(
                expr.posicao,
                format!(
                    "A lista \"{nome}\" é do tipo lista {} e não pode receber uma lista {}.",
                    tipo.nome(),
                    origem.nome()
                ),
            )),
            Tipo::Escalar(t) => Err(erro(
                expr.posicao,
                format!(
                    "A lista \"{nome}\" precisa receber outra lista ou uma sequência entre colchetes, mas recebeu {}.",
                    t.nome()
                ),
            )),
            _ => Ok(()),
        }
    }

    // ------------------------------------------------------------------
    // Chamadas
    // ------------------------------------------------------------------

    fn argumentos(
        &mut self,
        sub: &Rc<Subprograma>,
        argumentos: &[Expressao],
        pos: Posicao,
    ) -> Resultado<()> {
        let nome = &sub.nome;
        if argumentos.len() != sub.parametros.len() {
            return Err(erro(
                pos,
                format!(
                    "\"{nome}\" requer {} parâmetro(s).\n\nForam informados {}.",
                    sub.parametros.len(),
                    argumentos.len()
                ),
            ));
        }
        for (parametro, argumento) in sub.parametros.iter().zip(argumentos) {
            let alvo = format!("O parâmetro \"{}\" de \"{nome}\"", parametro.nome);

            if parametro.altera {
                let TipoExpressao::Variavel(variavel) = &argumento.tipo else {
                    return Err(erro(
                        argumento.posicao,
                        format!(
                            "O parâmetro \"{}\" de \"{nome}\" usa altera, então precisa receber o nome de uma variável, \
                             não um valor calculado.",
                            parametro.nome
                        ),
                    ));
                };
                match (parametro.tipo, self.encontrar(variavel)) {
                    (_, None) => {
                        return Err(erro(
                            argumento.posicao,
                            format!("A variável ou lista \"{variavel}\" não foi declarada."),
                        ));
                    }
                    (TipoParametro::Escalar(t), Some(Simbolo::Variavel(Some(tv)))) if t != tv => {
                        return Err(erro(
                            argumento.posicao,
                            format!(
                                "{alvo} é {} e usa altera, mas \"{variavel}\" é {}. Com altera, os tipos precisam ser iguais.",
                                t.nome(),
                                tv.nome()
                            ),
                        ));
                    }
                    (TipoParametro::Lista, Some(Simbolo::Variavel(_))) => {
                        return Err(erro(
                            argumento.posicao,
                            format!("{alvo} requer uma lista, mas \"{variavel}\" não é uma lista."),
                        ));
                    }
                    _ => {}
                }
            }

            match parametro.tipo {
                TipoParametro::Escalar(tipo) => {
                    let t = self.expressao_como(argumento, Some(tipo))?;
                    if matches!(t, Tipo::Lista(_)) {
                        return Err(erro(
                            argumento.posicao,
                            format!(
                                "O parâmetro \"{}\" de \"{nome}\" esperava um valor {}, mas recebeu uma lista.",
                                parametro.nome,
                                tipo.nome()
                            ),
                        ));
                    }
                    compativel(t, tipo, &alvo, argumento.posicao)?;
                }
                TipoParametro::Lista => {
                    if matches!(&argumento.tipo, TipoExpressao::Lista(itens) if itens.is_empty()) {
                        return Err(erro(
                            argumento.posicao,
                            format!(
                                "Não é possível determinar o tipo de uma lista vazia informada diretamente no parâmetro \"{}\" de \"{nome}\". \
                                 Declare a lista antes de passá-la.",
                                parametro.nome
                            ),
                        ));
                    }
                    let t = self.expressao(argumento)?;
                    if let Tipo::Escalar(_) = t {
                        let detalhe = match &argumento.tipo {
                            TipoExpressao::Variavel(n) => format!(", mas \"{n}\" é {}", t.nome()),
                            _ => format!(", mas recebeu {}", t.nome()),
                        };
                        return Err(erro(
                            argumento.posicao,
                            format!(
                                "O parâmetro \"{}\" de \"{nome}\" requer uma lista{detalhe}.",
                                parametro.nome
                            ),
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    // ------------------------------------------------------------------
    // Expressões
    // ------------------------------------------------------------------

    fn expressao(&mut self, expr: &Expressao) -> Resultado<Tipo> {
        self.expressao_como(expr, None)
    }

    /// `esperado` é o tipo que o `pergunte` vai produzir neste lugar.
    fn expressao_como(&mut self, expr: &Expressao, esperado: Option<TipoDado>) -> Resultado<Tipo> {
        let pos = expr.posicao;
        Ok(match &expr.tipo {
            TipoExpressao::Inteiro(_) => Tipo::Escalar(TipoDado::Inteiro),
            TipoExpressao::Real(_) => Tipo::Escalar(TipoDado::Real),
            TipoExpressao::Logico(_) => Tipo::Escalar(TipoDado::Logico),
            TipoExpressao::Texto(partes) => {
                self.interpolacao(partes)?;
                Tipo::Escalar(TipoDado::Texto)
            }
            TipoExpressao::Pergunte(partes) => {
                self.interpolacao(partes)?;
                Tipo::Escalar(esperado.unwrap_or(TipoDado::Texto))
            }

            TipoExpressao::Variavel(nome) => match self.encontrar(nome) {
                Some(s) => s.tipo(),
                None => {
                    return Err(erro(
                        pos,
                        format!("A variável ou lista \"{nome}\" não foi declarada."),
                    ));
                }
            },

            TipoExpressao::Lista(elementos) => {
                let mut tipo: Option<TipoDado> = None;
                let mut desconhecido = false;
                for elemento in elementos {
                    match self.expressao(elemento)? {
                        Tipo::Lista(_) => {
                            return Err(erro(
                                elemento.posicao,
                                "Listas dentro de listas não são permitidas.",
                            ));
                        }
                        Tipo::Desconhecido => desconhecido = true,
                        Tipo::Escalar(t) => {
                            tipo = Some(match (tipo, t) {
                                (None, t) => t,
                                (Some(a), b) if a == b => a,
                                (Some(TipoDado::Inteiro), TipoDado::Real)
                                | (Some(TipoDado::Real), TipoDado::Inteiro) => TipoDado::Real,
                                (Some(a), b) => {
                                    return Err(erro(
                                        pos,
                                        format!(
                                            "Uma lista só pode ter itens do mesmo tipo, mas esta mistura {} e {}.",
                                            a.nome(),
                                            b.nome()
                                        ),
                                    ));
                                }
                            });
                        }
                    }
                }
                Tipo::Lista(if desconhecido { None } else { tipo })
            }

            TipoExpressao::AcessoLista { nome, indice } => {
                let t = self.tipo_da_lista(nome, pos)?;
                self.indice(indice, nome)?;
                t.map(Tipo::Escalar).unwrap_or(Tipo::Desconhecido)
            }

            TipoExpressao::Unaria { operador, valor } => {
                let t = self.expressao(valor)?;
                match operador {
                    OperadorUnario::Nao => {
                        if !matches!(t, Tipo::Escalar(TipoDado::Logico) | Tipo::Desconhecido) {
                            return Err(erro(
                                valor.posicao,
                                format!(
                                    "A condição precisa resultar em verdadeiro ou falso, mas resultou em {}.",
                                    t.nome()
                                ),
                            ));
                        }
                        Tipo::Escalar(TipoDado::Logico)
                    }
                    OperadorUnario::Negativo => {
                        if t.numerico() == Some(false) {
                            return Err(erro(
                                pos,
                                format!(
                                    "O operador \"-\" precisa de um número, mas recebeu {}.",
                                    t.nome()
                                ),
                            ));
                        }
                        t
                    }
                }
            }

            TipoExpressao::Binaria {
                esquerda,
                operador,
                direita,
            } => {
                let a = self.expressao(esquerda)?;
                let b = self.expressao(direita)?;
                self.binaria(a, *operador, b, esquerda, direita, pos)?
            }

            TipoExpressao::Chamada { nome, argumentos } => {
                if nome == "tamanho" {
                    if argumentos.len() != 1 {
                        return Err(erro(
                            pos,
                            format!(
                                "\"tamanho\" requer exatamente uma lista.\n\nForam informados {} argumento(s).",
                                argumentos.len()
                            ),
                        ));
                    }
                    let t = self.expressao(&argumentos[0])?;
                    if let Tipo::Escalar(_) = t {
                        return Err(erro(
                            argumentos[0].posicao,
                            format!(
                                "A função \"tamanho\" só pode ser usada com uma lista, mas recebeu {}.",
                                t.nome()
                            ),
                        ));
                    }
                    return Ok(Tipo::Escalar(TipoDado::Inteiro));
                }
                let Some(sub) = self.subprogramas.get(nome).cloned() else {
                    return Err(erro(
                        pos,
                        format!("A função \"{nome}\" não foi encontrada."),
                    ));
                };
                let Some(retorno) = sub.retorno else {
                    return Err(erro(
                        pos,
                        format!(
                            "\"{nome}\" é uma rotina e não produz um valor. Ela não pode ser usada dentro de uma expressão."
                        ),
                    ));
                };
                self.argumentos(&sub, argumentos, pos)?;
                match retorno {
                    TipoRetorno::Escalar(t) => Tipo::Escalar(t),
                    TipoRetorno::Lista(t) => Tipo::Lista(Some(t)),
                }
            }
        })
    }

    fn interpolacao(&self, partes: &[ParteTexto]) -> Resultado<()> {
        for parte in partes {
            if let ParteTexto::Variavel {
                nome,
                linha,
                coluna,
            } = parte
            {
                let pos = Posicao {
                    linha: *linha,
                    coluna: *coluna,
                };
                match self.encontrar(nome) {
                    None => {
                        return Err(erro(
                            pos,
                            format!("A variável ou lista \"{nome}\" não foi declarada."),
                        ));
                    }
                    Some(Simbolo::Lista(_)) => {
                        return Err(erro(
                            pos,
                            format!(
                                "A interpolação \"{{{nome}}}\" aceita apenas variáveis simples, não listas. \
                                 Para mostrar a lista, use mostre {nome}."
                            ),
                        ));
                    }
                    Some(Simbolo::Variavel(_)) => {}
                }
            }
        }
        Ok(())
    }

    fn binaria(
        &self,
        a: Tipo,
        op: OperadorBinario,
        b: Tipo,
        esq: &Expressao,
        dir: &Expressao,
        pos: Posicao,
    ) -> Resultado<Tipo> {
        use OperadorBinario::*;
        use TipoDado::*;
        let simbolo = op.simbolo();

        if op == E || op == Ou {
            for (t, e) in [(a, esq), (b, dir)] {
                if !matches!(t, Tipo::Escalar(Logico) | Tipo::Desconhecido) {
                    return Err(erro(
                        e.posicao,
                        format!(
                            "A condição precisa resultar em verdadeiro ou falso, mas resultou em {}.",
                            t.nome()
                        ),
                    ));
                }
            }
            return Ok(Tipo::Escalar(Logico));
        }

        if matches!(a, Tipo::Lista(_)) || matches!(b, Tipo::Lista(_)) {
            return Err(erro(
                pos,
                format!("O operador \"{simbolo}\" não pode ser usado diretamente com listas."),
            ));
        }

        let so_numeros = || {
            erro(
                pos,
                format!(
                    "O operador \"{simbolo}\" só pode ser usado com números, mas recebeu {} e {}.",
                    a.nome(),
                    b.nome()
                ),
            )
        };
        let algum_desconhecido = a == Tipo::Desconhecido || b == Tipo::Desconhecido;

        Ok(match op {
            Soma => match (a, b) {
                (Tipo::Escalar(Inteiro), Tipo::Escalar(Inteiro)) => Tipo::Escalar(Inteiro),
                (Tipo::Escalar(Texto), _) | (_, Tipo::Escalar(Texto)) => Tipo::Escalar(Texto),
                _ if algum_desconhecido => Tipo::Desconhecido,
                _ if a.numerico() == Some(true) && b.numerico() == Some(true) => {
                    Tipo::Escalar(Real)
                }
                _ => return Err(so_numeros()),
            },
            Subtracao | Multiplicacao | Resto => {
                if a.numerico() == Some(false) || b.numerico() == Some(false) {
                    return Err(so_numeros());
                }
                match (a, b) {
                    (Tipo::Escalar(Inteiro), Tipo::Escalar(Inteiro)) => Tipo::Escalar(Inteiro),
                    (Tipo::Escalar(Real), _) | (_, Tipo::Escalar(Real)) => Tipo::Escalar(Real),
                    _ => Tipo::Desconhecido,
                }
            }
            Divisao => {
                if a.numerico() == Some(false) || b.numerico() == Some(false) {
                    return Err(so_numeros());
                }
                Tipo::Escalar(Real)
            }
            DivisaoInteira => {
                let inteiro_ou_desconhecido =
                    |t: Tipo| matches!(t, Tipo::Escalar(Inteiro) | Tipo::Desconhecido);
                if !inteiro_ou_desconhecido(a) || !inteiro_ou_desconhecido(b) {
                    return Err(erro(
                        pos,
                        format!(
                            "O operador \"div\" faz divisão inteira e só pode ser usado com inteiros, mas recebeu {} e {}. \
                             Para dividir reais, use /.",
                            a.nome(),
                            b.nome()
                        ),
                    ));
                }
                Tipo::Escalar(Inteiro)
            }
            Igual | Diferente => {
                if let (Tipo::Escalar(x), Tipo::Escalar(y)) = (a, b) {
                    let numeros = |t: TipoDado| t == Inteiro || t == Real;
                    if x != y && !(numeros(x) && numeros(y)) {
                        return Err(erro(
                            pos,
                            format!(
                                "Não é possível comparar {} com {} usando \"{simbolo}\". Os dois lados precisam ser do mesmo tipo.",
                                x.nome(),
                                y.nome()
                            ),
                        ));
                    }
                }
                Tipo::Escalar(Logico)
            }
            Maior | Menor | MaiorIgual | MenorIgual => {
                if a.numerico() == Some(false) || b.numerico() == Some(false) {
                    return Err(erro(
                        pos,
                        format!(
                            "O operador \"{simbolo}\" só pode comparar números, mas recebeu {} e {}.",
                            a.nome(),
                            b.nome()
                        ),
                    ));
                }
                Tipo::Escalar(Logico)
            }
            E | Ou => unreachable!("tratados acima"),
        })
    }
}

// ----------------------------------------------------------------------
// Tipos compatíveis
// ----------------------------------------------------------------------

/// `origem` pode ser guardado onde se espera `destino`? (inteiro vira real)
fn aceita(origem: TipoDado, destino: TipoDado) -> bool {
    origem == destino || (origem == TipoDado::Inteiro && destino == TipoDado::Real)
}

fn compativel(t: Tipo, destino: TipoDado, alvo: &str, pos: Posicao) -> Resultado<()> {
    match t {
        Tipo::Escalar(origem) if !aceita(origem, destino) => {
            Err(erro(pos, mensagem_conversao(alvo, destino, origem.nome())))
        }
        Tipo::Lista(_) => Err(erro(pos, mensagem_conversao(alvo, destino, &t.nome()))),
        _ => Ok(()),
    }
}
