//! Motor de abstracción y generador de estructuras (versiones heurísticas de juguete).
//!
//! Aquí es donde un sistema real pondría aprendizaje, síntesis de lemas o
//! generalización simbólica. El contrato (traits en `emerge-core`) no cambia.

use std::collections::BTreeSet;

use emerge_core::{
    AbstractionEngine, ErrorEntry, Foundations, KnowledgeEntry, Pattern, Structure,
    StructureGenerator,
};

/// Extrae patrones:
/// * `Dead{k}`: refutado en n <= `dead_at_most` (falla enseguida).
/// * `Promising{k}`: validado con m >= `promising_min_m` (aguanta un rango no trivial).
///
/// Usa los fundamentos para acotar `k` (descarta lo que cae fuera del dominio).
pub struct HeuristicAbstraction {
    pub dead_at_most: u64,
    pub promising_min_m: u64,
}

impl Default for HeuristicAbstraction {
    fn default() -> Self {
        HeuristicAbstraction {
            dead_at_most: 3,
            promising_min_m: 10,
        }
    }
}

impl AbstractionEngine for HeuristicAbstraction {
    fn distill(
        &self,
        f: &Foundations,
        knowledge: &[KnowledgeEntry],
        errors: &[ErrorEntry],
    ) -> Vec<Pattern> {
        let mut out = BTreeSet::new();
        for e in errors {
            if let (Some((k, _)), Some(at)) = (e.claim.as_quad_prime(), e.counterexample.at) {
                if at <= self.dead_at_most && k <= f.k_max {
                    out.insert(Pattern::Dead { k });
                }
            }
        }
        for e in knowledge {
            if let Some((k, m)) = e.claim.as_quad_prime() {
                if m >= self.promising_min_m && k <= f.k_max {
                    out.insert(Pattern::Promising { k });
                }
            }
        }
        out.into_iter().collect()
    }
}

/// Convierte patrones en guía de búsqueda: evitar lo muerto, explorar lo prometedor y su vecindad.
/// `AvoidK` siempre gana sobre `PreferK`.
pub struct NeighbourhoodGenerator;

impl StructureGenerator for NeighbourhoodGenerator {
    fn generate(&self, f: &Foundations, patterns: &[Pattern]) -> Vec<Structure> {
        let avoid: BTreeSet<u64> = patterns
            .iter()
            .filter_map(|p| {
                if let Pattern::Dead { k } = p {
                    Some(*k)
                } else {
                    None
                }
            })
            .collect();
        let mut prefer = BTreeSet::new();
        for p in patterns {
            if let Pattern::Promising { k } = p {
                for cand in [k.saturating_sub(1), *k, k.saturating_add(1)] {
                    if (1..=f.k_max).contains(&cand) && !avoid.contains(&cand) {
                        prefer.insert(cand);
                    }
                }
            }
        }
        avoid
            .into_iter()
            .map(Structure::AvoidK)
            .chain(prefer.into_iter().map(Structure::PreferK))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emerge_core::{Claim, Counterexample, Evidence};

    #[test]
    fn learns_dead_and_promising_and_avoid_wins() {
        let f = Foundations::toy();
        let knowledge = vec![KnowledgeEntry {
            claim: Claim::quad_prime(41, 39),
            evidence: Evidence {
                method: "t".into(),
                detail: String::new(),
            },
        }];
        let errors = vec![ErrorEntry {
            claim: Claim::quad_prime(42, 7),
            counterexample: Counterexample {
                at: Some(0),
                detail: String::new(),
            },
        }];
        let patterns = HeuristicAbstraction::default().distill(&f, &knowledge, &errors);
        assert!(patterns.contains(&Pattern::Dead { k: 42 }));
        assert!(patterns.contains(&Pattern::Promising { k: 41 }));

        let s = NeighbourhoodGenerator.generate(&f, &patterns);
        assert!(s.contains(&Structure::AvoidK(42)));
        assert!(s.contains(&Structure::PreferK(41)));
        assert!(s.contains(&Structure::PreferK(40)));
        assert!(!s.contains(&Structure::PreferK(42))); // 42 está muerto: Avoid gana
    }
}
