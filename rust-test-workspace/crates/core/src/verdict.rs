/// Certificado que respalda una validación (prueba, traza, resultado de SMT, etc.).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub method: String,
    pub detail: String,
}

/// Contraejemplo que respalda una refutación. Se guarda: el conocimiento
/// negativo alimenta la abstracción.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counterexample {
    /// Posición del fallo, si el dominio la tiene (en el juguete: el `n` que falla).
    pub at: Option<u64>,
    pub detail: String,
}

/// Qué le falta a una hipótesis para poder juzgarla.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap {
    pub missing: String,
    /// Mayor = más urgente. La cola de pendientes ordena por este valor.
    pub priority: u8,
}

/// Las tres salidas del verificador independiente. El compilador obliga a
/// manejar las tres en cada consumidor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Validated(Evidence),
    Refuted(Counterexample),
    Incomplete(Gap),
}

