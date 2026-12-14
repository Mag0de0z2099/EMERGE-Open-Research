//! Verificador independiente.
//!
//! * Dos métodos distintos (división por tentativa y criba) -> [`QuorumVerifier`]:
//!   una hipótesis solo entra al repositorio si TODOS los métodos coinciden.
//! * [`VerifierWorker`] es el único componente que posee la `VerifierCap` y los
//!   escritores de los stores.

use std::sync::Arc;

use emerge_core::{
    Claim, Counterexample, ErrorEntry, Evidence, Gap, Hypothesis, KnowledgeEntry, PendingItem,
    Provenance, Unverified, Verdict, Verifier, VerifierCap,
};
use emerge_stores::{LogWriter, PendingQueue};

fn unknown_family(c: &Claim) -> Verdict {
    Verdict::Incomplete(Gap {
        missing: format!("familia desconocida: {}", c.family),
        priority: 0,
    })
}

const MAX_CANDIDATE_VALUE: u64 = 10_000_000;
const MAX_SIEVE_ENTRIES: usize = MAX_CANDIDATE_VALUE as usize + 1;

fn budget_gap(m: u64, budget: u64) -> Verdict {
    Verdict::Incomplete(Gap {
        missing: format!("rango m={m} excede el presupuesto del verificador ({budget})"),
        priority: 5,
    })
}

fn resource_gap(detail: impl Into<String>) -> Verdict {
    Verdict::Incomplete(Gap {
        missing: detail.into(),
        priority: 10,
    })
}

/// Evalúa n²+n+k sin permitir overflow. Los valores fuera del límite operativo
/// del prototipo se consideran trabajo incompleto, no una refutación.
fn quad_value(n: u64, k: u64) -> Option<u64> {
    let square = n.checked_mul(n)?;
    let value = square.checked_add(n)?.checked_add(k)?;
    (value <= MAX_CANDIDATE_VALUE).then_some(value)
}

fn composite(n: u64, k: u64, v: u64) -> Verdict {
    Verdict::Refuted(Counterexample {
        at: Some(n),
        detail: format!("{n}^2+{n}+{k} = {v} es compuesto"),
    })
}

/// Método 1: división por tentativa.
pub struct TrialDivisionVerifier {
    pub budget: u64,
}

fn is_prime_trial(v: u64) -> bool {
    if v < 2 {
        return false;
    }
    let mut d = 2;
    while d <= v / d {
        if v.is_multiple_of(d) {
            return false;
        }
        d += 1;
    }
    true
}

impl Verifier for TrialDivisionVerifier {
    fn name(&self) -> &str {
        "trial-division"
    }
    fn verify(&self, h: &Hypothesis<Unverified>) -> Verdict {
        let Some((k, m)) = h.claim().as_quad_prime() else {
            return unknown_family(h.claim());
        };
        if m > self.budget {
            return budget_gap(m, self.budget);
        }
        for n in 0..=m {
            let Some(v) = quad_value(n, k) else {
                return resource_gap(format!(
                    "n²+n+k excede el límite seguro ({MAX_CANDIDATE_VALUE}) o u64"
                ));
            };
            if !is_prime_trial(v) {
                return composite(n, k, v);
            }
        }
        Verdict::Validated(Evidence {
            method: self.name().into(),
            detail: format!("exhaustivo n=0..={m}"),
        })
    }
}

/// Método 2: criba de Eratóstenes (algoritmo distinto, resultado debe coincidir).
pub struct SieveVerifier {
    pub budget: u64,
}

impl Verifier for SieveVerifier {
    fn name(&self) -> &str {
        "sieve"
    }
    fn verify(&self, h: &Hypothesis<Unverified>) -> Verdict {
        let Some((k, m)) = h.claim().as_quad_prime() else {
            return unknown_family(h.claim());
        };
        if m > self.budget {
            return budget_gap(m, self.budget);
        }
        let Some(max_u64) = quad_value(m, k) else {
            return resource_gap(format!(
                "límite de criba supera {MAX_CANDIDATE_VALUE} o u64"
            ));
        };
        let Ok(max) = usize::try_from(max_u64) else {
            return resource_gap("límite de criba no representable como usize");
        };
        if max >= MAX_SIEVE_ENTRIES {
            return resource_gap(format!(
                "criba requiere {} entradas; máximo permitido: {MAX_SIEVE_ENTRIES}",
                max.saturating_add(1)
            ));
        }
        let Some(entries) = max.checked_add(1) else {
            return resource_gap("tamaño de criba desbordado");
        };
        let mut is_p = Vec::new();
        if is_p.try_reserve_exact(entries).is_err() {
            return resource_gap("memoria insuficiente para construir la criba");
        }
        is_p.resize(entries, true);
        is_p[0] = false;
        if max >= 1 {
            is_p[1] = false;
        }
        let mut i = 2;
        while i * i <= max {
            if is_p[i] {
                let mut j = i * i;
                while j <= max {
                    is_p[j] = false;
                    j += i;
                }
            }
            i += 1;
        }
        for n in 0..=m {
            let Some(v) = quad_value(n, k) else {
                return resource_gap(format!(
                    "n²+n+k excede el límite seguro ({MAX_CANDIDATE_VALUE}) o u64"
                ));
            };
            let Ok(index) = usize::try_from(v) else {
                return resource_gap("índice de criba no representable como usize");
            };
            if !is_p[index] {
                return composite(n, k, v);
            }
        }
        Verdict::Validated(Evidence {
            method: self.name().into(),
            detail: format!("criba hasta {max}"),
        })
    }
}

/// Exige acuerdo entre métodos independientes.
/// * Cualquier `Refuted` -> `Refuted`.
/// * Todos `Validated` -> `Validated` (evidencia combinada).
/// * Cualquier otra mezcla -> `Incomplete` (el desacuerdo es información).
pub struct QuorumVerifier {
    members: Vec<Box<dyn Verifier>>,
}

impl QuorumVerifier {
    pub fn new(members: Vec<Box<dyn Verifier>>) -> Self {
        QuorumVerifier { members }
    }
}

impl Verifier for QuorumVerifier {
    fn name(&self) -> &str {
        "quorum"
    }
    fn verify(&self, h: &Hypothesis<Unverified>) -> Verdict {
        if self.members.is_empty() {
            return Verdict::Incomplete(Gap {
                missing: "quórum sin miembros".into(),
                priority: 10,
            });
        }
        let verdicts: Vec<(&str, Verdict)> = self
            .members
            .iter()
            .map(|v| (v.name(), v.verify(h)))
            .collect();

        if let Some((_, r)) = verdicts
            .iter()
            .find(|(_, v)| matches!(v, Verdict::Refuted(_)))
        {
            return r.clone();
        }
        if verdicts
            .iter()
            .all(|(_, v)| matches!(v, Verdict::Validated(_)))
        {
            let methods: Vec<&str> = verdicts.iter().map(|(n, _)| *n).collect();
            let details: Vec<String> = verdicts
                .iter()
                .filter_map(|(n, v)| match v {
                    Verdict::Validated(e) => Some(format!("{n}: {}", e.detail)),
                    _ => None,
                })
                .collect();
            return Verdict::Validated(Evidence {
                method: format!("quorum[{}]", methods.join("+")),
                detail: details.join("; "),
            });
        }
        // Mezcla de Validated/Incomplete: quedarse con la brecha más urgente.
        let mut gap = Gap {
            missing: "desacuerdo entre verificadores".into(),
            priority: 1,
        };
        for (_, v) in &verdicts {
            if let Verdict::Incomplete(g) = v {
                if g.priority >= gap.priority {
                    gap = g.clone();
                }
            }
        }
        Verdict::Incomplete(gap)
    }
}

/// Resultado de procesar una hipótesis (para métricas del runtime).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Validated,
    Refuted,
    Incomplete,
    /// Ya estaba registrada (los stores deduplican por contenido): no cuenta como novedad.
    Duplicate,
}

/// Único dueño de la `VerifierCap` y de los escritores de los stores.
pub struct VerifierWorker {
    cap: VerifierCap,
    verifier: Arc<dyn Verifier>,
    knowledge: LogWriter<KnowledgeEntry>,
    errors: LogWriter<ErrorEntry>,
    pending: PendingQueue,
}

impl VerifierWorker {
    pub fn new(
        cap: VerifierCap,
        verifier: Arc<dyn Verifier>,
        knowledge: LogWriter<KnowledgeEntry>,
        errors: LogWriter<ErrorEntry>,
        pending: PendingQueue,
    ) -> Self {
        VerifierWorker {
            cap,
            verifier,
            knowledge,
            errors,
            pending,
        }
    }

    /// Juzga y persiste. Es el único camino hacia los stores.
    pub fn process(&self, h: Hypothesis<Unverified>, prov: Provenance) -> Outcome {
        let id = h.id();
        match self.verifier.verify(&h) {
            Verdict::Validated(evidence) => {
                // La única vía a Hypothesis<Validated> exige la capacidad.
                let v = h.validate(&self.cap, evidence);
                let seq = self.knowledge.append(
                    id,
                    prov,
                    KnowledgeEntry {
                        claim: v.claim().clone(),
                        evidence: v.evidence().clone(),
                    },
                );
                if seq.is_some() {
                    Outcome::Validated
                } else {
                    Outcome::Duplicate
                }
            }
            Verdict::Refuted(counterexample) => {
                let seq = self.errors.append(
                    id,
                    prov,
                    ErrorEntry {
                        claim: h.claim().clone(),
                        counterexample,
                    },
                );
                if seq.is_some() {
                    Outcome::Refuted
                } else {
                    Outcome::Duplicate
                }
            }
            Verdict::Incomplete(gap) => {
                let fresh = self.pending.push(
                    &self.cap,
                    PendingItem {
                        claim: h.claim().clone(),
                        gap,
                    },
                );
                if fresh {
                    Outcome::Incomplete
                } else {
                    Outcome::Duplicate
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emerge_core::Origin;

    fn hyp(k: u64, m: u64) -> Hypothesis<Unverified> {
        Hypothesis::new(Claim::quad_prime(k, m), Origin::new("test", 0))
    }

    fn quorum(budget: u64) -> QuorumVerifier {
        QuorumVerifier::new(vec![
            Box::new(TrialDivisionVerifier { budget }),
            Box::new(SieveVerifier { budget }),
        ])
    }

    #[test]
    fn euler_polynomial_is_validated_up_to_39() {
        assert!(matches!(
            quorum(200).verify(&hyp(41, 39)),
            Verdict::Validated(_)
        ));
    }

    #[test]
    fn euler_polynomial_fails_at_40_with_witness() {
        match quorum(200).verify(&hyp(41, 40)) {
            Verdict::Refuted(c) => assert_eq!(c.at, Some(40)), // 1681 = 41^2
            other => panic!("esperaba Refuted, obtuve {other:?}"),
        }
    }

    #[test]
    fn over_budget_is_incomplete() {
        assert!(matches!(
            quorum(200).verify(&hyp(41, 500)),
            Verdict::Incomplete(_)
        ));
    }

    #[test]
    fn disagreement_is_incomplete_not_validated() {
        let q = QuorumVerifier::new(vec![
            Box::new(TrialDivisionVerifier { budget: 200 }),
            Box::new(SieveVerifier { budget: 10 }), // presupuesto menor -> Incomplete
        ]);
        assert!(matches!(q.verify(&hyp(41, 39)), Verdict::Incomplete(_)));
    }

    #[test]
    fn huge_polynomial_is_rejected_without_overflow() {
        let h = hyp(u64::MAX, u64::MAX);
        assert!(matches!(
            TrialDivisionVerifier { budget: u64::MAX }.verify(&h),
            Verdict::Incomplete(_)
        ));
        assert!(matches!(
            SieveVerifier { budget: u64::MAX }.verify(&h),
            Verdict::Incomplete(_)
        ));
    }

    #[test]
    fn sieve_refuses_values_over_resource_limit() {
        let h = hyp(10_000_001, 0);
        assert!(matches!(
            SieveVerifier { budget: 10 }.verify(&h),
            Verdict::Incomplete(_)
        ));
    }

    #[test]
    fn trial_division_handles_large_prime_without_square_overflow() {
        assert!(is_prime_trial(4_294_967_291));
    }
}
