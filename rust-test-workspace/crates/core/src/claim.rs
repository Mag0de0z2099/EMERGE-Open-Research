use crate::id::Id;

/// Afirmación que un explorador propone y el verificador juzga.
///
/// Es deliberadamente genérica (`family` + `params`) para que el núcleo no
/// dependa de un dominio. El dominio de juguete incluido es `quad_prime`:
/// "n² + n + k es primo para todo 0 <= n <= m" (el polinomio de Euler es k = 41, m = 39).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Claim {
    pub family: String,
    pub params: Vec<u64>,
}

impl Claim {
    pub const QUAD_PRIME: &'static str = "quad_prime";

    pub fn new(family: impl Into<String>, params: Vec<u64>) -> Self {
        Claim {
            family: family.into(),
            params,
        }
    }

    /// Dominio de juguete: n² + n + k primo para todo n en 0..=m.
    pub fn quad_prime(k: u64, m: u64) -> Self {
        Claim::new(Self::QUAD_PRIME, vec![k, m])
    }

    /// Devuelve `(k, m)` si esta afirmación es del dominio `quad_prime`.
    pub fn as_quad_prime(&self) -> Option<(u64, u64)> {
        match (self.family.as_str(), self.params.as_slice()) {
            (Self::QUAD_PRIME, [k, m]) => Some((*k, *m)),
            _ => None,
        }
    }

    pub fn id(&self) -> Id {
        Id::of(self)
    }

    pub fn describe(&self) -> String {
        match self.as_quad_prime() {
            Some((k, m)) => format!("n^2+n+{k} es primo para 0<=n<={m}"),
            None => format!("{}{:?}", self.family, self.params),
        }
    }
}
