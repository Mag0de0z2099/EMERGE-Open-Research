//! # emerge-core
//!
//! Tipos y contratos del ciclo de descubrimiento:
//!
//! ```text
//! Exploradores -> Hipótesis<Unverified> -> Verificador -> Verdict
//!   Validated  -> repositorio de conocimiento
//!   Refuted    -> registro de errores
//!   Incomplete -> investigación pendiente
//! (conocimiento + errores + fundamentos) -> abstracción -> estructuras -> Exploradores
//! ```
//!
//! Este crate no tiene dependencias externas. Solo define *qué* es cada pieza,
//! no *cómo* se implementa.

pub mod authority;
pub mod claim;
pub mod foundations;
pub mod hypothesis;
pub mod id;
pub mod knowledge;
pub mod traits;
pub mod verdict;

pub use authority::VerifierCap;
pub use claim::Claim;
pub use foundations::Foundations;
pub use hypothesis::{Hypothesis, Origin, Unverified, Validated};
pub use id::Id;
pub use knowledge::{ErrorEntry, KnowledgeEntry, PendingItem, Pattern, Provenance, Structure};
pub use traits::{AbstractionEngine, ExploreContext, Explorer, StructureGenerator, Verifier};
pub use verdict::{Counterexample, Evidence, Gap, Verdict};

