//! Exploradores. Este crate NO depende de `emerge-stores` ni de `emerge-verifier`:
//! por el grafo de dependencias no puede escribir en ningún store.

use std::collections::BTreeSet;

use emerge_core::{Claim, ExploreContext, Explorer, Hypothesis, Origin, Structure, Unverified};

/// PRNG xorshift64* (sin dependencias, determinista).
pub struct XorShift(u64);

impl XorShift {
    pub fn new(seed: u64) -> Self {
        XorShift(seed.max(1))
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// Entero en [lo, hi].
    pub fn range(&mut self, lo: u64, hi: u64) -> u64 {
        assert!(lo <= hi, "rango inválido: lo debe ser <= hi");
        let width = (hi as u128) - (lo as u128) + 1;
        lo + (u128::from(self.next_u64()) % width) as u64
    }
}

/// Explorador del dominio de juguete.
///
/// 1. Refina las investigaciones pendientes que le asignan (parte el rango `m` a la mitad).
/// 2. Con el presupuesto restante propone hipótesis nuevas, guiado por las
///    estructuras (`PreferK` / `AvoidK`) y con algo de exploración aleatoria.
pub struct QuadExplorer {
    name: String,
    rng: XorShift,
    /// Probabilidad (en %) de proponer un rango grande que el verificador no podrá cerrar.
    pub ambition_pct: u64,
}

impl QuadExplorer {
    pub fn new(name: impl Into<String>, seed: u64) -> Self {
        QuadExplorer {
            name: name.into(),
            rng: XorShift::new(seed),
            ambition_pct: 25,
        }
    }
}

impl Explorer for QuadExplorer {
    fn name(&self) -> &str {
        &self.name
    }

    fn explore(&mut self, ctx: &ExploreContext<'_>) -> Vec<Hypothesis<Unverified>> {
        let mut out = Vec::new();

        // 1) Refinar pendientes. Comparten el presupuesto total de salida.
        for item in ctx.pending.iter().take(ctx.budget) {
            if let Some((k, m)) = item.claim.as_quad_prime() {
                let refined = Claim::quad_prime(k, (m / 2).max(1));
                let origin = Origin::new(&self.name, ctx.cycle).with_parent(item.claim.id());
                out.push(Hypothesis::new(refined, origin));
            }
        }

        // 2) Guía de las estructuras.
        let prefer: Vec<u64> = ctx
            .structures
            .iter()
            .filter_map(|s| {
                if let Structure::PreferK(k) = s {
                    Some(*k)
                } else {
                    None
                }
            })
            .collect();
        let avoid: BTreeSet<u64> = ctx
            .structures
            .iter()
            .filter_map(|s| {
                if let Structure::AvoidK(k) = s {
                    Some(*k)
                } else {
                    None
                }
            })
            .collect();

        let mut attempts = 0;
        let attempt_limit = ctx.budget.saturating_mul(20);
        while ctx.foundations.k_max > 0 && out.len() < ctx.budget && attempts < attempt_limit {
            attempts += 1;
            let guided = !prefer.is_empty() && self.rng.range(0, 2) != 0; // ~2/3 guiado
            let k = if guided {
                prefer[self.rng.range(0, prefer.len() as u64 - 1) as usize]
            } else {
                self.rng.range(1, ctx.foundations.k_max)
            };
            if avoid.contains(&k) {
                continue;
            }
            let m = if self.rng.range(1, 100) <= self.ambition_pct {
                self.rng.range(201, 400)
            } else {
                self.rng.range(5, 60)
            };
            out.push(Hypothesis::new(
                Claim::quad_prime(k, m),
                Origin::new(&self.name, ctx.cycle),
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emerge_core::Foundations;

    #[test]
    fn respects_budget_and_avoid() {
        let f = Foundations::toy();
        let structures = vec![Structure::AvoidK(7), Structure::PreferK(41)];
        let mut ex = QuadExplorer::new("e0", 42);
        let ctx = ExploreContext {
            cycle: 1,
            foundations: &f,
            structures: &structures,
            pending: &[],
            budget: 50,
        };
        let hs = ex.explore(&ctx);
        assert!(hs.len() <= 50 && !hs.is_empty());
        assert!(hs.iter().all(|h| h.claim().as_quad_prime().unwrap().0 != 7));
    }

    #[test]
    fn range_supports_full_u64_interval() {
        let mut rng = XorShift::new(1);
        let mut raw_rng = XorShift::new(1);
        for _ in 0..100 {
            let value = rng.range(0, u64::MAX);
            assert_eq!(value, raw_rng.next_u64());
        }
    }

    #[test]
    #[should_panic(expected = "rango inválido")]
    fn range_rejects_reversed_bounds() {
        XorShift::new(1).range(10, 1);
    }

    #[test]
    fn pending_refinements_share_the_total_output_budget() {
        let f = Foundations::toy();
        let pending = (0..10)
            .map(|i| emerge_core::PendingItem {
                claim: Claim::quad_prime(41 + i, 20),
                gap: emerge_core::Gap {
                    missing: "test".into(),
                    priority: 1,
                },
            })
            .collect::<Vec<_>>();
        let mut ex = QuadExplorer::new("budget-test", 9);
        let ctx = ExploreContext {
            cycle: 1,
            foundations: &f,
            structures: &[],
            pending: &pending,
            budget: 3,
        };
        assert_eq!(ex.explore(&ctx).len(), 3);
    }
}
