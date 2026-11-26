//! Valores da Rubra em tempo de execução.

use crate::ast::TipoDado;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Inteiro(i64),
    Real(f64),
    Texto(String),
    Logico(bool),
    Lista(Lista),
}

/// Lista com o tipo dos itens. `tipo` é `None` apenas para a lista literal vazia `[]`,
/// que se adapta ao tipo de quem a recebe.
#[derive(Debug, Clone, PartialEq)]
pub struct Lista {
    pub tipo: Option<TipoDado>,
    pub itens: Vec<Valor>,
}

impl Valor {
    /// Nome do tipo, para mensagens: "inteiro", "real", "texto", "logico" ou "lista inteiro".
    pub fn nome_tipo(&self) -> String {
        match self {
            Valor::Inteiro(_) => "inteiro".into(),
            Valor::Real(_) => "real".into(),
            Valor::Texto(_) => "texto".into(),
            Valor::Logico(_) => "logico".into(),
            Valor::Lista(l) => match l.tipo {
                Some(t) => format!("lista {}", t.nome()),
                None => "lista".into(),
            },
        }
    }

    pub fn tipo_escalar(&self) -> Option<TipoDado> {
        match self {
            Valor::Inteiro(_) => Some(TipoDado::Inteiro),
            Valor::Real(_) => Some(TipoDado::Real),
            Valor::Texto(_) => Some(TipoDado::Texto),
            Valor::Logico(_) => Some(TipoDado::Logico),
            Valor::Lista(_) => None,
        }
    }

    /// Converte o valor para o tipo pedido, se for compatível.
    /// Inteiro vira real automaticamente; nenhuma outra conversão é feita.
    pub fn converter(self, tipo: TipoDado) -> Result<Valor, Valor> {
        match (self, tipo) {
            (v @ Valor::Inteiro(_), TipoDado::Inteiro) => Ok(v),
            (Valor::Inteiro(n), TipoDado::Real) => Ok(Valor::Real(n as f64)),
            (v @ Valor::Real(_), TipoDado::Real) => Ok(v),
            (v @ Valor::Texto(_), TipoDado::Texto) => Ok(v),
            (v @ Valor::Logico(_), TipoDado::Logico) => Ok(v),
            (outro, _) => Err(outro),
        }
    }

    /// Texto exibido pelo `mostre` e pela interpolação.
    pub fn formatar(&self) -> String {
        match self {
            Valor::Inteiro(n) => n.to_string(),
            Valor::Real(r) => formatar_real(*r),
            Valor::Texto(t) => t.clone(),
            Valor::Logico(true) => "verdadeiro".into(),
            Valor::Logico(false) => "falso".into(),
            Valor::Lista(l) => {
                let itens: Vec<String> = l
                    .itens
                    .iter()
                    .map(|item| match item {
                        Valor::Texto(t) => format!("\"{t}\""),
                        outro => outro.formatar(),
                    })
                    .collect();
                format!("[{}]", itens.join("; "))
            }
        }
    }
}

/// Real no formato brasileiro: 8.5 → "8,5"; 5.0 → "5".
pub fn formatar_real(valor: f64) -> String {
    if valor == 0.0 {
        return "0".into();
    }
    format!("{valor}").replace('.', ",")
}

/// Lê um real no formato brasileiro: "8,5", "-3", "10".
pub fn ler_real(texto: &str) -> Option<f64> {
    let (inteira, decimais) = match texto.split_once(',') {
        Some((i, d)) => (i, Some(d)),
        None => (texto, None),
    };
    let digitos = inteira.strip_prefix('-').unwrap_or(inteira);
    if digitos.is_empty() || !digitos.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if let Some(d) = decimais
        && (d.is_empty() || !d.chars().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    let normalizado = match decimais {
        Some(d) => format!("{inteira}.{d}"),
        None => inteira.to_string(),
    };
    normalizado.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Lê um inteiro: "16", "-3".
pub fn ler_inteiro(texto: &str) -> Option<i64> {
    let digitos = texto.strip_prefix('-').unwrap_or(texto);
    if digitos.is_empty() || !digitos.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    texto.parse().ok()
}
