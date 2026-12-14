//! Demo: `cargo run -p emerge-runtime --release -- [ciclos] [semilla]`

use emerge_core::{Foundations, Structure};
use emerge_runtime::{Components, Config, Runtime, StopReason};

fn main() {
    let mut args = std::env::args().skip(1);
    let max_cycles: u64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(25);
    let seed: u64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(2024);

    let cfg = Config {
        max_cycles,
        ..Config::default()
    };
    let mut rt = Runtime::new(cfg, Foundations::toy(), Components::toy(seed, true));

    println!("emerge: ciclo de descubrimiento (dominio de juguete: n^2+n+k primo)\n");
    let s = rt.run();

    println!("\n== Resumen ==");
    match &s.stop {
        StopReason::MaxCycles => println!("parada: máximo de ciclos ({})", s.cycles_run),
        StopReason::Stagnated(n) => {
            println!("parada: estancamiento ({n} ciclos sin validar nada nuevo)")
        }
        StopReason::Gate(w) => println!("parada: gate humano ({w})"),
    }
    println!(
        "conocimiento: {} | errores: {} | pendientes: {}",
        s.knowledge.len(),
        s.errors.len(),
        s.pending_left
    );

    let mut notable: Vec<_> = s
        .knowledge
        .iter()
        .filter_map(|e| e.claim.as_quad_prime().filter(|(_, m)| *m >= 10))
        .collect();
    notable.sort();
    println!("\nValidaciones no triviales (m >= 10), emergidas del ciclo:");
    for (k, m) in notable {
        println!("  k={k:<3} m={m:<3}  -> n^2+n+{k} primo para n=0..={m}");
    }

    let avoid = s
        .structures
        .iter()
        .filter(|x| matches!(x, Structure::AvoidK(_)))
        .count();
    let prefer = s
        .structures
        .iter()
        .filter(|x| matches!(x, Structure::PreferK(_)))
        .count();
    println!("\nEstructuras aprendidas: {avoid} AvoidK, {prefer} PreferK");
    println!(
        "Auditoría final: {} afirmaciones ya no se sostienen",
        s.audit_failures.len()
    );
}
