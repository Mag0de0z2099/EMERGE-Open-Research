use crate::claim::Claim;
use crate::verdict::{Counterexample, Evidence, Gap};

/// Metadatos de procedencia de cada registro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Provenance {
    pub cycle: u64,
    pub foundations_version: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeEntry {
    pub claim: Claim,
    pub evidence: Evidence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorEntry {
    pub claim: Claim,
    pub counterexample: Counterexample,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingItem {
    pub claim: Claim,
    pub gap: Gap,
}

/// Regularidad que el motor de abstracción extrae de conocimiento + errores.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pattern {
    /// Parámetro que se sostuvo en un rango no trivial.
    Promising { k: u64 },
    /// Parámetro que falla enseguida.
    Dead { k: u64 },
}

/// Estructura que el generador entrega a los exploradores como guía de búsqueda.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Structure {
    PreferK(u64),
    AvoidK(u64),
}

