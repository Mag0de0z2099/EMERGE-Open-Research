use std::marker::PhantomData;

use crate::authority::VerifierCap;
use crate::claim::Claim;
use crate::id::Id;
use crate::verdict::Evidence;

/// Estado: aún no juzgada.
#[derive(Debug, Clone, Copy)]
pub struct Unverified;
/// Estado: validada por el verificador.
#[derive(Debug, Clone, Copy)]
pub struct Validated;

/// Quién propuso la hipótesis y cuándo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    pub explorer: String,
    pub cycle: u64,
    /// Hipótesis de la que deriva (p. ej. al refinar una pendiente).
    pub parent: Option<Id>,
}

impl Origin {
    pub fn new(explorer: impl Into<String>, cycle: u64) -> Self {
        Origin {
            explorer: explorer.into(),
            cycle,
            parent: None,
        }
    }
    pub fn with_parent(mut self, parent: Id) -> Self {
        self.parent = Some(parent);
        self
    }
}

/// Hipótesis con *typestate*.
///
/// Los campos son privados: fuera de este crate solo se puede crear una
/// `Hypothesis<Unverified>` con [`Hypothesis::new`]. La única vía a
/// `Hypothesis<Validated>` es [`Hypothesis::validate`], que exige `&VerifierCap`.
///
/// ```compile_fail
/// use emerge_core::*;
/// // No se puede fabricar una hipótesis validada a mano: campos privados.
/// let _h = Hypothesis::<Validated> { .. };
/// ```
///
/// ```compile_fail
/// use emerge_core::*;
/// // Tampoco hay constructor `new` para el estado Validated.
/// let _h = Hypothesis::<Validated>::new(Claim::quad_prime(1, 1), Origin::new("x", 0));
/// ```
#[derive(Debug)]
pub struct Hypothesis<S> {
    claim: Claim,
    origin: Origin,
    evidence: Option<Evidence>,
    _state: PhantomData<S>,
}

impl<S> Hypothesis<S> {
    pub fn claim(&self) -> &Claim {
        &self.claim
    }
    pub fn origin(&self) -> &Origin {
        &self.origin
    }
    pub fn id(&self) -> Id {
        self.claim.id()
    }
}

impl Hypothesis<Unverified> {
    pub fn new(claim: Claim, origin: Origin) -> Self {
        Hypothesis {
            claim,
            origin,
            evidence: None,
            _state: PhantomData,
        }
    }

    /// Promueve a `Validated`. Requiere la capacidad del verificador.
    pub fn validate(self, _cap: &VerifierCap, evidence: Evidence) -> Hypothesis<Validated> {
        Hypothesis {
            claim: self.claim,
            origin: self.origin,
            evidence: Some(evidence),
            _state: PhantomData,
        }
    }
}

impl Hypothesis<Validated> {
    pub fn evidence(&self) -> &Evidence {
        // Invariante: `validate` siempre fija la evidencia.
        self.evidence
            .as_ref()
            .expect("Validated siempre tiene evidencia")
    }
}
