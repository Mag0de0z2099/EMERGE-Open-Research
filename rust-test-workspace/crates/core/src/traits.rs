use crate::foundations::Foundations;
use crate::hypothesis::{Hypothesis, Unverified};
use crate::knowledge::{ErrorEntry, KnowledgeEntry, PendingItem, Pattern, Structure};
use crate::verdict::Verdict;

/// Lo que ve un explorador en cada ciclo. Es de solo lectura: no hay forma de
/// escribir en los stores desde aquí.
pub struct ExploreContext<'a> {
    pub cycle: u64,
    pub foundations: &'a Foundations,
    pub structures: &'a [Structure],
    /// Investigación pendiente asignada a este explorador (ya sacada de la cola).
    pub pending: &'a [PendingItem],
    /// Cuántas hipótesis nuevas como máximo (presupuesto por ciclo).
    pub budget: usize,
}

/// Agente explorador: propone hipótesis. Sustituible (LLM, búsqueda simbólica, heurística).
pub trait Explorer: Send {
    fn name(&self) -> &str;
    fn explore(&mut self, ctx: &ExploreContext<'_>) -> Vec<Hypothesis<Unverified>>;
}

/// Verificador independiente. Solo juzga: no escribe en ningún store.
pub trait Verifier: Send + Sync {
    fn name(&self) -> &str;
    fn verify(&self, hypothesis: &Hypothesis<Unverified>) -> Verdict;
}

/// Motor de abstracción: conocimiento + errores + fundamentos -> patrones.
pub trait AbstractionEngine: Send {
    fn distill(
        &self,
        foundations: &Foundations,
        knowledge: &[KnowledgeEntry],
        errors: &[ErrorEntry],
    ) -> Vec<Pattern>;
}

/// Generador de estructuras: patrones -> guía para los exploradores.
pub trait StructureGenerator: Send {
    fn generate(&self, foundations: &Foundations, patterns: &[Pattern]) -> Vec<Structure>;
}

