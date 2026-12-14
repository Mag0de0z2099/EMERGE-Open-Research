use std::sync::Arc;

use emerge_core::{Evidence, Foundations, Hypothesis, Unverified, Verdict, Verifier};
use emerge_runtime::{Components, Config, Runtime, StopReason};

#[test]
fn euler_polynomial_emerges_from_the_loop() {
    let mut rt = Runtime::new(
        Config::default(),
        Foundations::toy(),
        Components::toy(2024, false),
    );
    let s = rt.run();

    // Algo no trivial se descubrió y verificó con dos métodos independientes.
    let found_41 = s
        .knowledge
        .iter()
        .any(|e| matches!(e.claim.as_quad_prime(), Some((41, m)) if m >= 10));
    assert!(
        found_41,
        "k=41 debería emerger; conocimiento: {}",
        s.knowledge.len()
    );
    assert!(
        s.audit_failures.is_empty(),
        "una validación honesta no puede fallar la auditoría"
    );
    // Se aprendió de los errores.
    assert!(!s.structures.is_empty());
}

#[test]
fn run_is_deterministic() {
    let run = || {
        let mut rt = Runtime::new(
            Config::default(),
            Foundations::toy(),
            Components::toy(7, false),
        );
        let s = rt.run();
        let mut k: Vec<_> = s.knowledge.iter().map(|e| e.claim.params.clone()).collect();
        k.sort();
        (k, s.errors.len(), s.pending_left)
    };
    assert_eq!(run(), run());
}

#[test]
fn stagnation_stops_the_loop() {
    let cfg = Config {
        max_cycles: 500,
        stagnation_limit: 3,
        ..Config::default()
    };
    let mut rt = Runtime::new(cfg, Foundations::toy(), Components::toy(1, false));
    let s = rt.run();
    assert!(
        matches!(s.stop, StopReason::Stagnated(_)),
        "parada: {:?}",
        s.stop
    );
    assert!(s.cycles_run < 500);
}

/// Verificador defectuoso que valida todo: simula contaminación del repositorio.
struct AlwaysYes;
impl Verifier for AlwaysYes {
    fn name(&self) -> &str {
        "always-yes"
    }
    fn verify(&self, _: &Hypothesis<Unverified>) -> Verdict {
        Verdict::Validated(Evidence {
            method: "bug".into(),
            detail: "valida todo".into(),
        })
    }
}

#[test]
fn audit_catches_a_faulty_verifier() {
    let mut comps = Components::toy(3, false);
    comps.verifier = Arc::new(AlwaysYes); // el verificador primario falla
    let cfg = Config {
        max_cycles: 3,
        ..Config::default()
    };
    let mut rt = Runtime::new(cfg, Foundations::toy(), comps);
    let s = rt.run();
    assert!(
        !s.audit_failures.is_empty(),
        "el auditor independiente debe detectar validaciones falsas"
    );
}
