//! Interpretador da Rubra: executa a árvore sintática.
//!
//! Semântica:
//! - tipos verificados em cada declaração, atribuição, parâmetro e retorno;
//! - inteiro é aceito onde se espera real (vira real); o contrário não;
//! - listas são copiadas por valor (atribuição, parâmetros, `para cada`);
//! - rotinas e funções enxergam as variáveis globais, mas não as locais de quem chamou;
//! - `e` e `ou` têm curto-circuito; condições precisam ser lógicas;
//! - `enquanto` e `repita` param após 1.000.000 de repetições, com mensagem didática;
//! - `/` sempre resulta em real; `div` faz a divisão inteira (7 div 2 = 3);
//! - `contando` é sempre crescente; `decrescendo` conta para baixo;
//! - cada bloco `{ }` tem seu próprio escopo: o que é declarado dentro some no fim do bloco;
//! - parâmetros `altera` devolvem o valor final para a variável usada na chamada;
//! - `devolva` sozinho encerra uma rotina;
//! - resto por zero, estouro de inteiro e recursão infinita viram erros didáticos;
//! - comparar valores de tipos diferentes com `=` ou `!=` é um erro.

use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::rc::Rc;

use crate::ast::{
    Comando, Expressao, OperadorBinario, OperadorUnario, Posicao, Programa, Subprograma,
    TipoComando, TipoDado, TipoExpressao, TipoParametro, TipoRetorno,
};
use crate::diagnostico::Diagnostico;
use crate::token::ParteTexto;
use crate::valor::{Lista, Valor, ler_inteiro, ler_real};

type Resultado<T> = Result<T, Diagnostico>;

/// Limite de repetições de `enquanto` e `repita`.
pub const LIMITE_REPETICOES: u64 = 1_000_000;
/// Limite de chamadas aninhadas (recursão).
pub const LIMITE_CHAMADAS: usize = 5_000;

fn erro(pos: Posicao, mensagem: impl Into<String>) -> Diagnostico {
    Diagnostico::novo(pos.linha, pos.coluna, mensagem)
}

// ======================================================================
// AMBIENTE
// ======================================================================

#[derive(Debug, Clone)]
enum Registro {
    Variavel {
        tipo: TipoDado,
        valor: Option<Valor>,
    },
    Lista {
        tipo: TipoDado,
        itens: Vec<Valor>,
    },
}

type Escopo = HashMap<String, Registro>;

/// Um quadro por chamada de rotina/função. O quadro 0 é o programa principal,
/// e o primeiro escopo dele é o escopo global.
struct Quadro {
    escopos: Vec<Escopo>,
    /// Rotina ou função em execução (`None` no programa principal).
    subprograma: Option<Rc<Subprograma>>,
}

enum Fluxo {
    Normal,
    Devolver(Option<Valor>, Posicao),
}

pub struct Interpretador<'a> {
    quadros: Vec<Quadro>,
    subprogramas: HashMap<String, Rc<Subprograma>>,
    entrada: &'a mut dyn BufRead,
    saida: &'a mut dyn Write,
}

/// Executa um programa já analisado.
pub fn executar(
    programa: &Programa,
    entrada: &mut dyn BufRead,
    saida: &mut dyn Write,
) -> Resultado<()> {
    let mut interpretador = Interpretador {
        quadros: vec![Quadro {
            escopos: vec![Escopo::new()],
            subprograma: None,
        }],
        subprogramas: HashMap::new(),
        entrada,
        saida,
    };
    let resultado = interpretador.programa(programa);
    let _ = interpretador.saida.flush();
    resultado
}

impl Interpretador<'_> {
    fn programa(&mut self, programa: &Programa) -> Resultado<()> {
        // Rotinas e funções podem ser usadas antes de serem declaradas no arquivo.
        for comando in &programa.comandos {
            if let TipoComando::Subprograma(s) = &comando.tipo {
                if let Some(anterior) = self.subprogramas.get(&s.nome) {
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
                self.subprogramas.insert(s.nome.clone(), Rc::clone(s));
            }
        }

        for comando in &programa.comandos {
            self.comando(comando)?;
        }
        Ok(())
    }

    // ------------------------------------------------------------------
    // Variáveis
    // ------------------------------------------------------------------

    fn quadro(&mut self) -> &mut Quadro {
        self.quadros.last_mut().expect("sempre há um quadro")
    }

    fn encontrar(&self, nome: &str) -> Option<&Registro> {
        let quadro = self.quadros.last().expect("sempre há um quadro");
        for escopo in quadro.escopos.iter().rev() {
            if let Some(r) = escopo.get(nome) {
                return Some(r);
            }
        }
        if self.quadros.len() > 1 {
            return self.quadros[0].escopos[0].get(nome);
        }
        None
    }

    fn encontrar_mut(&mut self, nome: &str) -> Option<&mut Registro> {
        let n = self.quadros.len();
        let indice = self.quadros[n - 1]
            .escopos
            .iter()
            .rposition(|e| e.contains_key(nome));
        match indice {
            Some(i) => self.quadros[n - 1].escopos[i].get_mut(nome),
            None if n > 1 => self.quadros[0].escopos[0].get_mut(nome),
            None => None,
        }
    }

    fn existe_no_quadro(&self, nome: &str) -> bool {
        let quadro = self.quadros.last().expect("sempre há um quadro");
        quadro.escopos.iter().any(|e| e.contains_key(nome))
    }

    fn declarar(&mut self, nome: &str, registro: Registro, pos: Posicao) -> Resultado<()> {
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
        self.quadro()
            .escopos
            .last_mut()
            .expect("sempre há um escopo")
            .insert(nome.to_string(), registro);
        Ok(())
    }

    fn abrir_escopo(&mut self) {
        self.quadro().escopos.push(Escopo::new());
    }

    fn fechar_escopo(&mut self) {
        self.quadro().escopos.pop();
    }

    fn nao_declarada(nome: &str, pos: Posicao) -> Diagnostico {
        erro(
            pos,
            format!("A variável ou lista \"{nome}\" não foi declarada."),
        )
    }

    fn tipo_da_lista(&self, nome: &str, pos: Posicao) -> Resultado<TipoDado> {
        match self.encontrar(nome) {
            Some(Registro::Lista { tipo, .. }) => Ok(*tipo),
            Some(Registro::Variavel { .. }) => {
                Err(erro(pos, format!("\"{nome}\" não é uma lista.")))
            }
            None => Err(erro(pos, format!("A lista \"{nome}\" não foi declarada."))),
        }
    }

    fn itens_da_lista_mut(&mut self, nome: &str, pos: Posicao) -> Resultado<&mut Vec<Valor>> {
        match self.encontrar_mut(nome) {
            Some(Registro::Lista { itens, .. }) => Ok(itens),
            Some(Registro::Variavel { .. }) => {
                Err(erro(pos, format!("\"{nome}\" não é uma lista.")))
            }
            None => Err(erro(pos, format!("A lista \"{nome}\" não foi declarada."))),
        }
    }

    // ------------------------------------------------------------------
    // Comandos
    // ------------------------------------------------------------------

    fn bloco(&mut self, corpo: &[Comando]) -> Resultado<Fluxo> {
        self.abrir_escopo();
        let resultado = self.comandos(corpo);
        self.fechar_escopo();
        resultado
    }

    fn comandos(&mut self, corpo: &[Comando]) -> Resultado<Fluxo> {
        for comando in corpo {
            if let Fluxo::Devolver(v, p) = self.comando(comando)? {
                return Ok(Fluxo::Devolver(v, p));
            }
        }
        Ok(Fluxo::Normal)
    }

    fn comando(&mut self, comando: &Comando) -> Resultado<Fluxo> {
        let pos = comando.posicao;
        match &comando.tipo {
            TipoComando::DeclaracaoVariavel {
                tipo_dado,
                nome,
                valor,
            } => {
                let valor = match valor {
                    Some(expr) => {
                        let v = self.avaliar_como(expr, Some(*tipo_dado))?;
                        Some(converter(
                            v,
                            *tipo_dado,
                            &format!("\"{nome}\""),
                            expr.posicao,
                        )?)
                    }
                    None => None,
                };
                self.declarar(
                    nome,
                    Registro::Variavel {
                        tipo: *tipo_dado,
                        valor,
                    },
                    pos,
                )?;
            }

            TipoComando::DeclaracaoLista {
                tipo_elemento,
                nome,
                valor,
            } => {
                let itens = match valor {
                    Some(expr) => self.avaliar_lista_para(expr, *tipo_elemento, nome)?,
                    None => Vec::new(),
                };
                self.declarar(
                    nome,
                    Registro::Lista {
                        tipo: *tipo_elemento,
                        itens,
                    },
                    pos,
                )?;
            }

            TipoComando::Atribuicao { nome, valor } => match self.encontrar(nome) {
                Some(Registro::Lista { tipo, .. }) => {
                    let tipo = *tipo;
                    let novos = self.avaliar_lista_para(valor, tipo, nome)?;
                    if let Some(Registro::Lista { itens, .. }) = self.encontrar_mut(nome) {
                        *itens = novos;
                    }
                }
                Some(Registro::Variavel { tipo, .. }) => {
                    let tipo = *tipo;
                    let v = self.avaliar_como(valor, Some(tipo))?;
                    let v = converter(v, tipo, &format!("\"{nome}\""), valor.posicao)?;
                    if let Some(Registro::Variavel { valor, .. }) = self.encontrar_mut(nome) {
                        *valor = Some(v);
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
                let i = self.avaliar_indice(indice, nome)?;
                let v = self.avaliar_como(valor, Some(tipo))?;
                let v = converter(
                    v,
                    tipo,
                    &format!("A posição {i} de \"{nome}\""),
                    valor.posicao,
                )?;
                let itens = self.itens_da_lista_mut(nome, pos)?;
                let p = posicao_existente(nome, i, itens.len(), indice.posicao)?;
                itens[p] = v;
            }

            TipoComando::Adicione { valor, lista } => {
                let tipo = self.tipo_da_lista(lista, pos)?;
                let v = self.avaliar_como(valor, Some(tipo))?;
                let v = converter(
                    v,
                    tipo,
                    &format!("O novo elemento de \"{lista}\""),
                    valor.posicao,
                )?;
                self.itens_da_lista_mut(lista, pos)?.push(v);
            }

            TipoComando::Insira {
                valor,
                posicao,
                lista,
            } => {
                let tipo = self.tipo_da_lista(lista, pos)?;
                let v = self.avaliar_como(valor, Some(tipo))?;
                let v = converter(
                    v,
                    tipo,
                    &format!("O novo elemento de \"{lista}\""),
                    valor.posicao,
                )?;
                let i = self.avaliar_indice(posicao, lista)?;
                let itens = self.itens_da_lista_mut(lista, pos)?;
                let ultima = itens.len() as i64 + 1;
                if i < 1 || i > ultima {
                    return Err(erro(
                        posicao.posicao,
                        format!(
                            "Não é possível inserir na posição {i} da lista \"{lista}\". \
                             Para inserir um novo elemento, use uma posição de 1 até {ultima}."
                        ),
                    ));
                }
                itens.insert((i - 1) as usize, v);
            }

            TipoComando::Remova { lista, indice } => {
                self.tipo_da_lista(lista, pos)?;
                let i = self.avaliar_indice(indice, lista)?;
                let itens = self.itens_da_lista_mut(lista, pos)?;
                let p = posicao_existente(lista, i, itens.len(), indice.posicao)?;
                itens.remove(p);
            }

            TipoComando::Mostre(valor) => {
                let v = self.avaliar(valor)?;
                let texto = v.formatar();
                self.escrever_linha(&texto, pos)?;
            }

            TipoComando::Chamada { nome, argumentos } => {
                self.chamada_como_instrucao(nome, argumentos, pos)?;
            }

            TipoComando::Se {
                condicao,
                corpo,
                casos,
            } => {
                if self.condicao(condicao)? {
                    return self.bloco(corpo);
                }
                for caso in casos {
                    let entra = match &caso.condicao {
                        None => true,
                        Some(c) => self.condicao(c)?,
                    };
                    if entra {
                        return self.bloco(&caso.corpo);
                    }
                }
            }

            TipoComando::Contando {
                variavel,
                inicio,
                fim,
                decrescente,
                corpo,
            } => return self.contando(variavel, inicio, fim, *decrescente, corpo, pos),

            TipoComando::Enquanto { condicao, corpo } => {
                let mut repeticoes: u64 = 0;
                while self.condicao(condicao)? {
                    if let Fluxo::Devolver(v, p) = self.bloco(corpo)? {
                        return Ok(Fluxo::Devolver(v, p));
                    }
                    repeticoes += 1;
                    if repeticoes > LIMITE_REPETICOES {
                        return Err(erro(
                            pos,
                            "A estrutura \"enquanto\" executou vezes demais.\n\n\
                             Talvez a condição nunca esteja se tornando falsa.",
                        ));
                    }
                }
            }

            TipoComando::Repita { corpo, condicao } => {
                let mut repeticoes: u64 = 0;
                loop {
                    // A condição de "ate que" enxerga as variáveis declaradas no bloco.
                    self.abrir_escopo();
                    let resultado = self.comandos(corpo).and_then(|fluxo| match fluxo {
                        Fluxo::Normal => self.condicao(condicao).map(|c| (Fluxo::Normal, c)),
                        devolver => Ok((devolver, true)),
                    });
                    self.fechar_escopo();
                    let (fluxo, terminou) = resultado?;
                    if let Fluxo::Devolver(v, p) = fluxo {
                        return Ok(Fluxo::Devolver(v, p));
                    }
                    if terminou {
                        break;
                    }
                    repeticoes += 1;
                    if repeticoes > LIMITE_REPETICOES {
                        return Err(erro(
                            pos,
                            "A estrutura \"repita\" executou vezes demais.\n\n\
                             Talvez a condição de \"ate que\" nunca esteja sendo alcançada.",
                        ));
                    }
                }
            }

            TipoComando::ParaCada {
                variavel,
                origem,
                corpo,
            } => return self.para_cada(variavel, origem, corpo, pos),

            // Já registrados antes da execução.
            TipoComando::Subprograma(_) => {}

            TipoComando::Devolva(valor) => {
                let Some(expr) = valor else {
                    return Ok(Fluxo::Devolver(None, pos));
                };
                let sub = self.quadros.last().and_then(|q| q.subprograma.clone());
                let v = match sub.as_ref().and_then(|s| s.retorno.map(|r| (s, r))) {
                    // Lista literal: cada item é conferido com o tipo do resultado.
                    Some((s, TipoRetorno::Lista(tipo)))
                        if matches!(expr.tipo, TipoExpressao::Lista(_)) =>
                    {
                        let TipoExpressao::Lista(elementos) = &expr.tipo else {
                            unreachable!()
                        };
                        let mut itens = Vec::with_capacity(elementos.len());
                        for (i, elemento) in elementos.iter().enumerate() {
                            let v = self.avaliar_como(elemento, Some(tipo))?;
                            let item = v.converter(tipo).map_err(|v| {
                                erro(
                                    elemento.posicao,
                                    format!(
                                        "A função \"{}\" deve resultar em lista {}, mas o elemento da posição {} é {}.",
                                        s.nome,
                                        tipo.nome(),
                                        i + 1,
                                        v.nome_tipo()
                                    ),
                                )
                            })?;
                            itens.push(item);
                        }
                        Valor::Lista(Lista {
                            tipo: Some(tipo),
                            itens,
                        })
                    }
                    Some((_, TipoRetorno::Escalar(tipo))) => self.avaliar_como(expr, Some(tipo))?,
                    _ => self.avaliar(expr)?,
                };
                return Ok(Fluxo::Devolver(Some(v), expr.posicao));
            }
        }
        Ok(Fluxo::Normal)
    }

    fn escrever_linha(&mut self, texto: &str, pos: Posicao) -> Resultado<()> {
        writeln!(self.saida, "{texto}")
            .map_err(|e| erro(pos, format!("Não foi possível escrever a saída: {e}")))
    }

    fn condicao(&mut self, expr: &Expressao) -> Resultado<bool> {
        let v = self.avaliar(expr)?;
        logico(v, expr.posicao)
    }

    fn contando(
        &mut self,
        variavel: &str,
        inicio: &Expressao,
        fim: &Expressao,
        decrescente: bool,
        corpo: &[Comando],
        pos: Posicao,
    ) -> Resultado<Fluxo> {
        let a = match self.avaliar(inicio)? {
            Valor::Inteiro(n) => n,
            outro => {
                return Err(erro(
                    inicio.posicao,
                    format!(
                        "O valor inicial de \"contando\" precisa ser inteiro, mas é {}.",
                        outro.nome_tipo()
                    ),
                ));
            }
        };
        let b = match self.avaliar(fim)? {
            Valor::Inteiro(n) => n,
            outro => {
                return Err(erro(
                    fim.posicao,
                    format!(
                        "O valor final de \"contando\" precisa ser inteiro, mas é {}.",
                        outro.nome_tipo()
                    ),
                ));
            }
        };
        if self.existe_no_quadro(variavel) {
            return Err(erro(
                pos,
                format!("O contador \"{variavel}\" já existe neste contexto."),
            ));
        }

        let mut atual = a;
        loop {
            let continua = if decrescente { atual >= b } else { atual <= b };
            if !continua {
                break;
            }
            self.abrir_escopo();
            self.quadro().escopos.last_mut().expect("escopo").insert(
                variavel.to_string(),
                Registro::Variavel {
                    tipo: TipoDado::Inteiro,
                    valor: Some(Valor::Inteiro(atual)),
                },
            );
            let resultado = self.bloco(corpo);
            self.fechar_escopo();
            if let Fluxo::Devolver(v, p) = resultado? {
                return Ok(Fluxo::Devolver(v, p));
            }
            atual = match if decrescente {
                atual.checked_sub(1)
            } else {
                atual.checked_add(1)
            } {
                Some(n) => n,
                None => break,
            };
        }
        Ok(Fluxo::Normal)
    }

    fn para_cada(
        &mut self,
        variavel: &str,
        origem: &Expressao,
        corpo: &[Comando],
        pos: Posicao,
    ) -> Resultado<Fluxo> {
        if self.existe_no_quadro(variavel) {
            return Err(erro(
                pos,
                format!(
                    "A variável \"{variavel}\" já existe neste contexto e não pode ser usada em \"para cada\"."
                ),
            ));
        }
        let lista = match self.avaliar(origem)? {
            Valor::Lista(l) => l,
            outro => {
                let detalhe = match &origem.tipo {
                    TipoExpressao::Variavel(n) => format!(", mas \"{n}\" é {}", outro.nome_tipo()),
                    _ => String::new(),
                };
                return Err(erro(
                    origem.posicao,
                    format!("A estrutura \"para cada\" requer uma lista após \"em\"{detalhe}."),
                ));
            }
        };
        let Some(tipo) = lista.tipo else {
            return Err(erro(
                origem.posicao,
                "Não é possível determinar o tipo de uma lista vazia usada diretamente em \"para cada\". \
                 Declare a lista antes de percorrê-la.",
            ));
        };

        // Os itens são copiados no início: mudar a lista dentro do laço não altera a repetição.
        for item in lista.itens {
            self.abrir_escopo();
            self.quadro().escopos.last_mut().expect("escopo").insert(
                variavel.to_string(),
                Registro::Variavel {
                    tipo,
                    valor: Some(item),
                },
            );
            let resultado = self.bloco(corpo);
            self.fechar_escopo();
            if let Fluxo::Devolver(v, p) = resultado? {
                return Ok(Fluxo::Devolver(v, p));
            }
        }
        Ok(Fluxo::Normal)
    }

    // ------------------------------------------------------------------
    // Listas
    // ------------------------------------------------------------------

    fn avaliar_indice(&mut self, expr: &Expressao, lista: &str) -> Resultado<i64> {
        match self.avaliar(expr)? {
            Valor::Inteiro(n) => Ok(n),
            outro => Err(erro(
                expr.posicao,
                format!(
                    "O índice da lista \"{lista}\" precisa ser um número inteiro, mas é {}.",
                    outro.nome_tipo()
                ),
            )),
        }
    }

    /// Avalia o valor de uma lista declarada como `lista <tipo> nome`, conferindo cada item.
    fn avaliar_lista_para(
        &mut self,
        expr: &Expressao,
        tipo: TipoDado,
        nome: &str,
    ) -> Resultado<Vec<Valor>> {
        if let TipoExpressao::Lista(elementos) = &expr.tipo {
            let mut itens = Vec::with_capacity(elementos.len());
            for (i, elemento) in elementos.iter().enumerate() {
                let v = self.avaliar_como(elemento, Some(tipo))?;
                if matches!(v, Valor::Lista(_)) {
                    return Err(erro(
                        elemento.posicao,
                        format!(
                            "A lista \"{nome}\" não aceita outra lista dentro dela. Listas dentro de listas não são permitidas."
                        ),
                    ));
                }
                itens.push(converter(
                    v,
                    tipo,
                    &format!("A posição {} de \"{nome}\"", i + 1),
                    elemento.posicao,
                )?);
            }
            return Ok(itens);
        }

        match self.avaliar(expr)? {
            Valor::Lista(l) => {
                if let Some(origem) = l.tipo
                    && !(origem == tipo || (origem == TipoDado::Inteiro && tipo == TipoDado::Real))
                {
                    return Err(erro(
                        expr.posicao,
                        format!(
                            "A lista \"{nome}\" é do tipo lista {} e não pode receber uma lista {}.",
                            tipo.nome(),
                            origem.nome()
                        ),
                    ));
                }
                l.itens
                    .into_iter()
                    .enumerate()
                    .map(|(i, v)| {
                        converter(
                            v,
                            tipo,
                            &format!("A posição {} de \"{nome}\"", i + 1),
                            expr.posicao,
                        )
                    })
                    .collect()
            }
            outro => Err(erro(
                expr.posicao,
                format!(
                    "A lista \"{nome}\" precisa receber outra lista ou uma sequência entre colchetes, mas recebeu {}.",
                    outro.nome_tipo()
                ),
            )),
        }
    }

    // ------------------------------------------------------------------
    // Rotinas e funções
    // ------------------------------------------------------------------

    fn chamada_como_instrucao(
        &mut self,
        nome: &str,
        argumentos: &[Expressao],
        pos: Posicao,
    ) -> Resultado<()> {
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
        self.chamar(&sub, argumentos, pos)?;
        Ok(())
    }

    fn chamada_como_valor(
        &mut self,
        nome: &str,
        argumentos: &[Expressao],
        pos: Posicao,
    ) -> Resultado<Valor> {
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
            // Lista guardada em variável: conta os itens sem copiar a lista.
            if let TipoExpressao::Variavel(n) = &argumentos[0].tipo
                && let Some(Registro::Lista { itens, .. }) = self.encontrar(n)
            {
                return Ok(Valor::Inteiro(itens.len() as i64));
            }
            return match self.avaliar(&argumentos[0])? {
                Valor::Lista(l) => Ok(Valor::Inteiro(l.itens.len() as i64)),
                outro => Err(erro(
                    argumentos[0].posicao,
                    format!(
                        "A função \"tamanho\" só pode ser usada com uma lista, mas recebeu {}.",
                        outro.nome_tipo()
                    ),
                )),
            };
        }
        let Some(sub) = self.subprogramas.get(nome).cloned() else {
            return Err(erro(
                pos,
                format!("A função \"{nome}\" não foi encontrada."),
            ));
        };
        if !sub.eh_funcao() {
            return Err(erro(
                pos,
                format!(
                    "\"{nome}\" é uma rotina e não produz um valor. Ela não pode ser usada dentro de uma expressão."
                ),
            ));
        }
        Ok(self
            .chamar(&sub, argumentos, pos)?
            .expect("funções sempre devolvem valor"))
    }

    fn chamar(
        &mut self,
        sub: &Rc<Subprograma>,
        argumentos: &[Expressao],
        pos: Posicao,
    ) -> Resultado<Option<Valor>> {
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
        if self.quadros.len() > LIMITE_CHAMADAS {
            return Err(erro(
                pos,
                format!(
                    "Há chamadas demais em andamento (mais de {LIMITE_CHAMADAS}). \
                     Talvez a recursão de \"{nome}\" nunca chegue à condição de parada."
                ),
            ));
        }

        // Avalia os argumentos no contexto de quem chama.
        let mut escopo = Escopo::new();
        let mut devolucoes: Vec<(String, String)> = Vec::new(); // (parâmetro, variável de quem chamou)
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
                self.conferir_altera(parametro.tipo, variavel, &alvo, argumento.posicao)?;
                devolucoes.push((parametro.nome.clone(), variavel.clone()));
            }

            let registro = match parametro.tipo {
                TipoParametro::Escalar(tipo) => {
                    let v = self.avaliar_como(argumento, Some(tipo))?;
                    if matches!(v, Valor::Lista(_)) {
                        return Err(erro(
                            argumento.posicao,
                            format!(
                                "O parâmetro \"{}\" de \"{nome}\" esperava um valor {}, mas recebeu uma lista.",
                                parametro.nome,
                                tipo.nome()
                            ),
                        ));
                    }
                    Registro::Variavel {
                        tipo,
                        valor: Some(converter(v, tipo, &alvo, argumento.posicao)?),
                    }
                }
                TipoParametro::Lista => match self.avaliar(argumento)? {
                    Valor::Lista(Lista {
                        tipo: Some(tipo),
                        itens,
                    }) => Registro::Lista { tipo, itens },
                    Valor::Lista(Lista { tipo: None, .. }) => {
                        return Err(erro(
                            argumento.posicao,
                            format!(
                                "Não é possível determinar o tipo de uma lista vazia informada diretamente no parâmetro \"{}\" de \"{nome}\". \
                                 Declare a lista antes de passá-la.",
                                parametro.nome
                            ),
                        ));
                    }
                    outro => {
                        let detalhe = match &argumento.tipo {
                            TipoExpressao::Variavel(n) => {
                                format!(", mas \"{n}\" é {}", outro.nome_tipo())
                            }
                            _ => format!(", mas recebeu {}", outro.nome_tipo()),
                        };
                        return Err(erro(
                            argumento.posicao,
                            format!(
                                "O parâmetro \"{}\" de \"{nome}\" requer uma lista{detalhe}.",
                                parametro.nome
                            ),
                        ));
                    }
                },
            };
            escopo.insert(parametro.nome.clone(), registro);
        }

        self.quadros.push(Quadro {
            escopos: vec![escopo],
            subprograma: Some(Rc::clone(sub)),
        });
        let resultado = self.comandos(&sub.corpo);
        let quadro = self.quadros.pop().expect("quadro da chamada");
        let fluxo = resultado?;

        // Parâmetros "altera": o valor final volta para a variável de quem chamou.
        for (parametro, variavel) in devolucoes {
            if let (Some(final_), Some(destino)) = (
                quadro.escopos[0].get(&parametro),
                self.encontrar_mut(&variavel),
            ) {
                match (final_, destino) {
                    (Registro::Variavel { valor: v, .. }, Registro::Variavel { valor, .. }) => {
                        *valor = v.clone()
                    }
                    (Registro::Lista { itens: novos, .. }, Registro::Lista { itens, .. }) => {
                        *itens = novos.clone()
                    }
                    _ => {}
                }
            }
        }

        match (&sub.retorno, fluxo) {
            (None, _) => Ok(None),
            (Some(_), Fluxo::Normal) => Err(erro(
                pos,
                format!(
                    "A função \"{nome}\" terminou sem devolver um valor. Use devolva em todos os caminhos da função."
                ),
            )),
            (Some(retorno), Fluxo::Devolver(v, p)) => {
                let v = v.expect("o parser exige valor em devolva de função");
                Ok(Some(validar_retorno(nome, *retorno, v, p)?))
            }
        }
    }

    fn conferir_altera(
        &self,
        tipo: TipoParametro,
        variavel: &str,
        alvo: &str,
        pos: Posicao,
    ) -> Resultado<()> {
        match (tipo, self.encontrar(variavel)) {
            (_, None) => Err(Self::nao_declarada(variavel, pos)),
            (TipoParametro::Lista, Some(Registro::Lista { .. })) => Ok(()),
            (TipoParametro::Lista, Some(Registro::Variavel { .. })) => Err(erro(
                pos,
                format!("{alvo} requer uma lista, mas \"{variavel}\" não é uma lista."),
            )),
            (TipoParametro::Escalar(t), Some(Registro::Variavel { tipo, .. })) => {
                if *tipo != t {
                    return Err(erro(
                        pos,
                        format!(
                            "{alvo} é {} e usa altera, mas \"{variavel}\" é {}. Com altera, os tipos precisam ser iguais.",
                            t.nome(),
                            tipo.nome()
                        ),
                    ));
                }
                Ok(())
            }
            (TipoParametro::Escalar(t), Some(Registro::Lista { .. })) => Err(erro(
                pos,
                format!(
                    "{alvo} esperava um valor {}, mas recebeu uma lista.",
                    t.nome()
                ),
            )),
        }
    }

    // ------------------------------------------------------------------
    // Expressões
    // ------------------------------------------------------------------

    fn avaliar(&mut self, expr: &Expressao) -> Resultado<Valor> {
        self.avaliar_como(expr, None)
    }

    /// `esperado` informa ao `pergunte` como interpretar o que foi digitado.
    fn avaliar_como(&mut self, expr: &Expressao, esperado: Option<TipoDado>) -> Resultado<Valor> {
        let pos = expr.posicao;
        match &expr.tipo {
            TipoExpressao::Inteiro(n) => Ok(Valor::Inteiro(*n)),
            TipoExpressao::Real(r) => Ok(Valor::Real(*r)),
            TipoExpressao::Logico(b) => Ok(Valor::Logico(*b)),
            TipoExpressao::Texto(partes) => Ok(Valor::Texto(self.interpolar(partes)?)),

            TipoExpressao::Variavel(nome) => match self.encontrar(nome) {
                Some(Registro::Variavel { valor: Some(v), .. }) => Ok(v.clone()),
                Some(Registro::Variavel { valor: None, .. }) => Err(erro(
                    pos,
                    format!(
                        "A variável \"{nome}\" ainda não possui um valor. Atribua um valor antes de usá-la."
                    ),
                )),
                Some(Registro::Lista { tipo, itens }) => Ok(Valor::Lista(Lista {
                    tipo: Some(*tipo),
                    itens: itens.clone(),
                })),
                None => Err(Self::nao_declarada(nome, pos)),
            },

            TipoExpressao::Lista(elementos) => {
                let mut itens = Vec::with_capacity(elementos.len());
                for elemento in elementos {
                    let v = self.avaliar(elemento)?;
                    if matches!(v, Valor::Lista(_)) {
                        return Err(erro(
                            elemento.posicao,
                            "Listas dentro de listas não são permitidas.",
                        ));
                    }
                    itens.push(v);
                }
                lista_literal(itens, pos)
            }

            TipoExpressao::AcessoLista { nome, indice } => {
                self.tipo_da_lista(nome, pos)?;
                let i = self.avaliar_indice(indice, nome)?;
                let Some(Registro::Lista { itens, .. }) = self.encontrar(nome) else {
                    unreachable!("conferido acima");
                };
                let p = posicao_existente(nome, i, itens.len(), pos)?;
                Ok(itens[p].clone())
            }

            TipoExpressao::Binaria {
                esquerda,
                operador,
                direita,
            } => self.binaria(esquerda, *operador, direita, pos),

            TipoExpressao::Unaria { operador, valor } => {
                let v = self.avaliar(valor)?;
                match operador {
                    OperadorUnario::Nao => Ok(Valor::Logico(!logico(v, valor.posicao)?)),
                    OperadorUnario::Negativo => match v {
                        Valor::Inteiro(n) => n.checked_neg().map(Valor::Inteiro).ok_or_else(|| {
                            erro(pos, "O resultado é grande demais para um inteiro.")
                        }),
                        Valor::Real(r) => Ok(Valor::Real(-r)),
                        outro => Err(erro(
                            pos,
                            format!(
                                "O operador \"-\" precisa de um número, mas recebeu {}.",
                                outro.nome_tipo()
                            ),
                        )),
                    },
                }
            }

            TipoExpressao::Pergunte(partes) => self.pergunte(partes, esperado, pos),

            TipoExpressao::Chamada { nome, argumentos } => {
                self.chamada_como_valor(nome, argumentos, pos)
            }
        }
    }

    fn interpolar(&mut self, partes: &[ParteTexto]) -> Resultado<String> {
        let mut texto = String::new();
        for parte in partes {
            match parte {
                ParteTexto::Literal(s) => texto.push_str(s),
                ParteTexto::Variavel {
                    nome,
                    linha,
                    coluna,
                } => {
                    let pos = Posicao {
                        linha: *linha,
                        coluna: *coluna,
                    };
                    match self.encontrar(nome) {
                        Some(Registro::Variavel { valor: Some(v), .. }) => {
                            texto.push_str(&v.formatar())
                        }
                        Some(Registro::Variavel { valor: None, .. }) => {
                            return Err(erro(
                                pos,
                                format!("A variável \"{nome}\" ainda não possui um valor."),
                            ));
                        }
                        Some(Registro::Lista { .. }) => {
                            return Err(erro(
                                pos,
                                format!(
                                    "A interpolação \"{{{nome}}}\" aceita apenas variáveis simples, não listas. \
                                     Para mostrar a lista, use mostre {nome}."
                                ),
                            ));
                        }
                        None => return Err(Self::nao_declarada(nome, pos)),
                    }
                }
            }
        }
        Ok(texto)
    }

    fn pergunte(
        &mut self,
        partes: &[ParteTexto],
        esperado: Option<TipoDado>,
        pos: Posicao,
    ) -> Resultado<Valor> {
        let mensagem = self.interpolar(partes)?;
        write!(self.saida, "{mensagem} ")
            .and_then(|_| self.saida.flush())
            .map_err(|e| erro(pos, format!("Não foi possível escrever a pergunta: {e}")))?;

        let mut linha = String::new();
        let lidos = self
            .entrada
            .read_line(&mut linha)
            .map_err(|e| erro(pos, format!("Não foi possível ler a resposta: {e}")))?;
        if lidos == 0 {
            return Err(erro(
                pos,
                "A entrada terminou antes que uma resposta fosse digitada.",
            ));
        }
        let resposta = linha.trim_end_matches(['\n', '\r']).to_string();
        let limpa = resposta.trim();

        match esperado {
            None | Some(TipoDado::Texto) => Ok(Valor::Texto(resposta)),
            Some(TipoDado::Inteiro) => ler_inteiro(limpa).map(Valor::Inteiro).ok_or_else(|| {
                erro(
                    pos,
                    format!("Era esperado um número inteiro.\n\nVocê informou: \"{resposta}\"."),
                )
            }),
            Some(TipoDado::Real) => ler_real(limpa).map(Valor::Real).ok_or_else(|| {
                let dica = if limpa.contains('.') {
                    format!(
                        "\n\nDica: use vírgula. Exemplo: {}",
                        limpa.replace('.', ",")
                    )
                } else {
                    String::new()
                };
                erro(
                    pos,
                    format!(
                        "Era esperado um número real usando vírgula como separador decimal.\n\n\
                         Exemplo: 8,5\n\nVocê informou: \"{resposta}\".{dica}"
                    ),
                )
            }),
            Some(TipoDado::Logico) => match crate::lexer::normalizar(limpa).as_str() {
                "verdadeiro" | "sim" => Ok(Valor::Logico(true)),
                "falso" | "nao" => Ok(Valor::Logico(false)),
                _ => Err(erro(
                    pos,
                    format!(
                        "Era esperado um valor lógico.\n\nUse \"verdadeiro\", \"falso\", \"sim\" ou \"não\".\n\n\
                         Você informou: \"{resposta}\"."
                    ),
                )),
            },
        }
    }

    fn binaria(
        &mut self,
        esq: &Expressao,
        op: OperadorBinario,
        dir: &Expressao,
        pos: Posicao,
    ) -> Resultado<Valor> {
        use OperadorBinario::*;

        // Curto-circuito.
        if op == E || op == Ou {
            let a = logico(self.avaliar(esq)?, esq.posicao)?;
            if (op == E && !a) || (op == Ou && a) {
                return Ok(Valor::Logico(a));
            }
            return Ok(Valor::Logico(logico(self.avaliar(dir)?, dir.posicao)?));
        }

        let a = self.avaliar(esq)?;
        let b = self.avaliar(dir)?;
        let simbolo = op.simbolo();

        if matches!(a, Valor::Lista(_)) || matches!(b, Valor::Lista(_)) {
            return Err(erro(
                pos,
                format!("O operador \"{simbolo}\" não pode ser usado diretamente com listas."),
            ));
        }

        let estouro = || {
            erro(
                pos,
                format!("O resultado de \"{simbolo}\" é grande demais para um inteiro."),
            )
        };

        match op {
            Soma => match (&a, &b) {
                (Valor::Inteiro(x), Valor::Inteiro(y)) => {
                    x.checked_add(*y).map(Valor::Inteiro).ok_or_else(estouro)
                }
                (Valor::Texto(_), _) | (_, Valor::Texto(_)) => {
                    Ok(Valor::Texto(format!("{}{}", a.formatar(), b.formatar())))
                }
                _ => numeros(&a, &b, simbolo, pos).map(|(x, y)| Valor::Real(x + y)),
            },
            Subtracao => match (&a, &b) {
                (Valor::Inteiro(x), Valor::Inteiro(y)) => {
                    x.checked_sub(*y).map(Valor::Inteiro).ok_or_else(estouro)
                }
                _ => numeros(&a, &b, simbolo, pos).map(|(x, y)| Valor::Real(x - y)),
            },
            Multiplicacao => match (&a, &b) {
                (Valor::Inteiro(x), Valor::Inteiro(y)) => {
                    x.checked_mul(*y).map(Valor::Inteiro).ok_or_else(estouro)
                }
                _ => numeros(&a, &b, simbolo, pos).map(|(x, y)| Valor::Real(x * y)),
            },
            Divisao => {
                let (x, y) = numeros(&a, &b, simbolo, pos)?;
                if y == 0.0 {
                    return Err(erro(pos, "Não é possível dividir por zero."));
                }
                Ok(Valor::Real(x / y))
            }
            DivisaoInteira => match (&a, &b) {
                (Valor::Inteiro(_), Valor::Inteiro(0)) => {
                    Err(erro(pos, "Não é possível dividir por zero."))
                }
                (Valor::Inteiro(x), Valor::Inteiro(y)) => {
                    x.checked_div(*y).map(Valor::Inteiro).ok_or_else(estouro)
                }
                _ => Err(erro(
                    pos,
                    format!(
                        "O operador \"div\" faz divisão inteira e só pode ser usado com inteiros, mas recebeu {} e {}. \
                         Para dividir reais, use /.",
                        a.nome_tipo(),
                        b.nome_tipo()
                    ),
                )),
            },
            Resto => match (&a, &b) {
                (Valor::Inteiro(_), Valor::Inteiro(0)) => Err(erro(
                    pos,
                    "Não é possível calcular o resto da divisão por zero.",
                )),
                (Valor::Inteiro(x), Valor::Inteiro(y)) => {
                    x.checked_rem(*y).map(Valor::Inteiro).ok_or_else(estouro)
                }
                _ => {
                    let (x, y) = numeros(&a, &b, simbolo, pos)?;
                    if y == 0.0 {
                        return Err(erro(
                            pos,
                            "Não é possível calcular o resto da divisão por zero.",
                        ));
                    }
                    Ok(Valor::Real(x % y))
                }
            },
            Igual | Diferente => {
                let iguais = iguais(&a, &b, simbolo, pos)?;
                Ok(Valor::Logico(if op == Igual { iguais } else { !iguais }))
            }
            Maior | Menor | MaiorIgual | MenorIgual => {
                let (x, y) = match numeros(&a, &b, simbolo, pos) {
                    Ok(par) => par,
                    Err(_) => {
                        return Err(erro(
                            pos,
                            format!(
                                "O operador \"{simbolo}\" só pode comparar números, mas recebeu {} e {}.",
                                a.nome_tipo(),
                                b.nome_tipo()
                            ),
                        ));
                    }
                };
                Ok(Valor::Logico(match op {
                    Maior => x > y,
                    Menor => x < y,
                    MaiorIgual => x >= y,
                    _ => x <= y,
                }))
            }
            E | Ou => unreachable!("tratados acima"),
        }
    }
}

// ======================================================================
// FUNÇÕES AUXILIARES
// ======================================================================

fn converter(valor: Valor, tipo: TipoDado, alvo: &str, pos: Posicao) -> Resultado<Valor> {
    valor
        .converter(tipo)
        .map_err(|recebido| erro(pos, mensagem_conversao(alvo, tipo, &recebido.nome_tipo())))
}

/// Mensagem de tipo incompatível, usada pelo interpretador e pelo verificador.
pub(crate) fn mensagem_conversao(alvo: &str, tipo: TipoDado, recebido: &str) -> String {
    let esperado = match tipo {
        TipoDado::Inteiro => "valores inteiros",
        TipoDado::Real => "números",
        TipoDado::Texto => "textos",
        TipoDado::Logico => "valores lógicos (verdadeiro ou falso)",
    };
    let mut mensagem = format!("{alvo} aceita apenas {esperado}, mas recebeu {recebido}.");
    if tipo == TipoDado::Inteiro && recebido == "real" {
        mensagem.push_str(
            "\n\nDica: a divisão com / sempre resulta em real. Para dividir inteiros sem casas decimais, use div. \
             Exemplo: 7 div 2 resulta em 3.",
        );
    }
    mensagem
}

fn logico(valor: Valor, pos: Posicao) -> Resultado<bool> {
    match valor {
        Valor::Logico(b) => Ok(b),
        outro => Err(erro(
            pos,
            format!(
                "A condição precisa resultar em verdadeiro ou falso, mas resultou em {}.",
                outro.nome_tipo()
            ),
        )),
    }
}

fn numeros(a: &Valor, b: &Valor, simbolo: &str, pos: Posicao) -> Resultado<(f64, f64)> {
    let numero = |v: &Valor| match v {
        Valor::Inteiro(n) => Some(*n as f64),
        Valor::Real(r) => Some(*r),
        _ => None,
    };
    match (numero(a), numero(b)) {
        (Some(x), Some(y)) => Ok((x, y)),
        _ => Err(erro(
            pos,
            format!(
                "O operador \"{simbolo}\" só pode ser usado com números, mas recebeu {} e {}.",
                a.nome_tipo(),
                b.nome_tipo()
            ),
        )),
    }
}

fn iguais(a: &Valor, b: &Valor, simbolo: &str, pos: Posicao) -> Resultado<bool> {
    match (a, b) {
        (Valor::Inteiro(x), Valor::Inteiro(y)) => Ok(x == y),
        (Valor::Inteiro(_) | Valor::Real(_), Valor::Inteiro(_) | Valor::Real(_)) => {
            let (x, y) = numeros(a, b, simbolo, pos)?;
            Ok(x == y)
        }
        (Valor::Texto(x), Valor::Texto(y)) => Ok(x == y),
        (Valor::Logico(x), Valor::Logico(y)) => Ok(x == y),
        _ => Err(erro(
            pos,
            format!(
                "Não é possível comparar {} com {} usando \"{simbolo}\". Os dois lados precisam ser do mesmo tipo.",
                a.nome_tipo(),
                b.nome_tipo()
            ),
        )),
    }
}

/// Converte a posição (1, 2, ...) em índice do vetor, conferindo se existe.
fn posicao_existente(nome: &str, i: i64, tamanho: usize, pos: Posicao) -> Resultado<usize> {
    if tamanho == 0 {
        return Err(erro(
            pos,
            format!("A lista \"{nome}\" está vazia e ainda não possui posições."),
        ));
    }
    if i < 1 || i as usize > tamanho {
        let dica = if i == 0 {
            " Na Rubra, as posições começam em 1."
        } else {
            ""
        };
        return Err(erro(
            pos,
            format!(
                "A posição {i} não existe na lista \"{nome}\". As posições válidas são de 1 até {tamanho}.{dica}"
            ),
        ));
    }
    Ok((i - 1) as usize)
}

/// Tipo de uma lista literal: o dos itens; inteiros e reais juntos viram reais.
fn lista_literal(itens: Vec<Valor>, pos: Posicao) -> Resultado<Valor> {
    let Some(primeiro) = itens.first() else {
        return Ok(Valor::Lista(Lista { tipo: None, itens }));
    };
    let mut tipo = primeiro
        .tipo_escalar()
        .expect("listas aninhadas já recusadas");
    for item in &itens[1..] {
        let t = item.tipo_escalar().expect("listas aninhadas já recusadas");
        tipo = match (tipo, t) {
            (a, b) if a == b => a,
            (TipoDado::Inteiro, TipoDado::Real) | (TipoDado::Real, TipoDado::Inteiro) => {
                TipoDado::Real
            }
            (a, b) => {
                return Err(erro(
                    pos,
                    format!(
                        "Uma lista só pode ter itens do mesmo tipo, mas esta mistura {} e {}.",
                        a.nome(),
                        b.nome()
                    ),
                ));
            }
        };
    }
    let itens = itens
        .into_iter()
        .map(|v| v.converter(tipo).expect("tipos conferidos"))
        .collect();
    Ok(Valor::Lista(Lista {
        tipo: Some(tipo),
        itens,
    }))
}

fn validar_retorno(
    nome: &str,
    retorno: TipoRetorno,
    valor: Valor,
    pos: Posicao,
) -> Resultado<Valor> {
    match retorno {
        TipoRetorno::Escalar(tipo) => {
            if matches!(valor, Valor::Lista(_)) {
                return Err(erro(
                    pos,
                    format!(
                        "A função \"{nome}\" deve resultar em {}, mas devolveu uma lista.",
                        tipo.nome()
                    ),
                ));
            }
            valor.converter(tipo).map_err(|v| {
                erro(
                    pos,
                    format!(
                        "A função \"{nome}\" deve resultar em {}, mas devolveu {}.",
                        tipo.nome(),
                        v.nome_tipo()
                    ),
                )
            })
        }
        TipoRetorno::Lista(tipo) => {
            let Valor::Lista(lista) = valor else {
                return Err(erro(
                    pos,
                    format!(
                        "A função \"{nome}\" deve resultar em lista {}, mas devolveu {}.",
                        tipo.nome(),
                        valor.nome_tipo()
                    ),
                ));
            };
            if let Some(origem) = lista.tipo
                && !(origem == tipo || (origem == TipoDado::Inteiro && tipo == TipoDado::Real))
            {
                return Err(erro(
                    pos,
                    format!(
                        "A função \"{nome}\" deve resultar em lista {}, mas devolveu uma lista {}.",
                        tipo.nome(),
                        origem.nome()
                    ),
                ));
            }
            let itens = lista
                .itens
                .into_iter()
                .map(|v| v.converter(tipo).expect("tipos conferidos"))
                .collect();
            Ok(Valor::Lista(Lista {
                tipo: Some(tipo),
                itens,
            }))
        }
    }
}
