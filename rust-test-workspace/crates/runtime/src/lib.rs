//! Runtime: raíz de composición y planificador del ciclo.
//!
//! Aquí (y solo aquí) se mintea la `VerifierCap` y se reparten lectores y escritores.
//!
//! Ciclo:
//! 1. Sacar investigación pendiente (por prioridad) y repartirla entre exploradores.
//! 2. Exploradores (hilos) -> canal acotado (backpressure) -> pool de verificadores.
//! 3. El `VerifierWorker` persiste: Validated / Refuted / Incomplete.
//! 4. Abstracción + generador de estructuras -> guía del siguiente ciclo.
//! 5. `Gate` (punto de intervención humana) y criterio de parada por estancamiento.
//! 6. Auditoría: re-verificar lo ya validado con un método independiente.

use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex};
use std::thread;

use emerge_abstraction::{HeuristicAbstraction, NeighbourhoodGenerator};
use emerge_core::{
    AbstractionEngine, Claim, ErrorEntry, ExploreContext, Explorer, Foundations, Hypothesis,
    KnowledgeEntry, Origin, Provenance, Structure, StructureGenerator, Unverified, Verdict,
    Verifier, VerifierCap,
};
use emerge_explorers::QuadExplorer;
use emerge_stores::{Log, LogReader, PendingQueue};
use emerge_verifier::{
    Outcome, QuorumVerifier, SieveVerifier, TrialDivisionVerifier, VerifierWorker,
};

#[derive(Clone, Debug)]
pub struct Config {
    pub max_cycles: u64,
    pub per_explorer_budget: usize,
    pub verifier_threads: usize,
    /// Parar si pasan N ciclos seguidos sin ninguna validación nueva.
    pub stagnation_limit: u64,
    pub pending_per_cycle: usize,
    /// Auditar cada N ciclos (0 = solo al final).
    pub audit_every: u64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            max_cycles: 25,
            per_explorer_budget: 40,
            verifier_threads: 2,
            stagnation_limit: 6,
            pending_per_cycle: 64,
            audit_every: 0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct CycleReport {
    pub cycle: u64,
    pub proposed: usize,
    pub validated: usize,
    pub refuted: usize,
    pub incomplete: usize,
    pub duplicate: usize,
    pub knowledge_total: usize,
    pub errors_total: usize,
    pub pending_left: usize,
    pub structures: usize,
    pub audit_failed: usize,
}

pub enum Decision {
    Continue,
    Halt(String),
}

/// Punto de intervención humana: se consulta tras cada ciclo.
pub trait Gate: Send {
    fn after_cycle(&mut self, report: &CycleReport) -> Decision;
}

/// Imprime una línea por ciclo y siempre continúa.
pub struct PrintGate;
impl Gate for PrintGate {
    fn after_cycle(&mut self, r: &CycleReport) -> Decision {
        println!(
            "ciclo {:>2} | propuestas {:>3} | +val {:>2} +ref {:>3} +inc {:>2} dup {:>2} | conocimiento {:>3} errores {:>4} pendientes {:>2} | estructuras {:>2}{}",
            r.cycle, r.proposed, r.validated, r.refuted, r.incomplete, r.duplicate,
            r.knowledge_total, r.errors_total, r.pending_left, r.structures,
            if r.audit_failed > 0 { format!(" | AUDITORÍA FALLÓ: {}", r.audit_failed) } else { String::new() },
        );
        Decision::Continue
    }
}

pub struct SilentGate;
impl Gate for SilentGate {
    fn after_cycle(&mut self, _: &CycleReport) -> Decision {
        Decision::Continue
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StopReason {
    MaxCycles,
    Stagnated(u64),
    Gate(String),
}

pub struct RunSummary {
    pub cycles_run: u64,
    pub stop: StopReason,
    pub knowledge: Vec<KnowledgeEntry>,
    pub errors: Vec<ErrorEntry>,
    pub pending_left: usize,
    pub structures: Vec<Structure>,
    pub audit_failures: Vec<Claim>,
    pub reports: Vec<CycleReport>,
}

/// Piezas intercambiables del sistema.
pub struct Components {
    pub explorers: Vec<Box<dyn Explorer>>,
    pub verifier: Arc<dyn Verifier>,
    pub auditor: Arc<dyn Verifier>,
    pub abstraction: Box<dyn AbstractionEngine>,
    pub generator: Box<dyn StructureGenerator>,
    pub gate: Box<dyn Gate>,
}

impl Components {
    /// Configuración del dominio de juguete: 3 exploradores, quórum de dos métodos,
    /// auditor independiente con presupuesto mayor.
    pub fn toy(seed: u64, verbose: bool) -> Self {
        Components {
            explorers: (0..3)
                .map(|i| {
                    Box::new(QuadExplorer::new(
                        format!("explorer-{i}"),
                        seed.wrapping_add(i * 7919 + 1),
                    )) as Box<dyn Explorer>
                })
                .collect(),
            verifier: Arc::new(QuorumVerifier::new(vec![
                Box::new(TrialDivisionVerifier { budget: 200 }),
                Box::new(SieveVerifier { budget: 200 }),
            ])),
            auditor: Arc::new(SieveVerifier { budget: 400 }),
            abstraction: Box::new(HeuristicAbstraction::default()),
            generator: Box::new(NeighbourhoodGenerator),
            gate: if verbose {
                Box::new(PrintGate)
            } else {
                Box::new(SilentGate)
            },
        }
    }
}

#[derive(Default)]
struct Counts {
    validated: usize,
    refuted: usize,
    incomplete: usize,
    duplicate: usize,
}

pub struct Runtime {
    cfg: Config,
    foundations: Arc<Foundations>,
    explorers: Vec<Box<dyn Explorer>>,
    auditor: Arc<dyn Verifier>,
    abstraction: Box<dyn AbstractionEngine>,
    generator: Box<dyn StructureGenerator>,
    gate: Box<dyn Gate>,
    worker: VerifierWorker,
    knowledge: LogReader<KnowledgeEntry>,
    errors: LogReader<ErrorEntry>,
    pending: PendingQueue,
    structures: Vec<Structure>,
}

impl Runtime {
    /// Raíz de composición: aquí se mintea la capacidad y se cablean los stores.
    pub fn new(cfg: Config, foundations: Foundations, c: Components) -> Self {
        let cap = VerifierCap::mint();
        let knowledge_log: Log<KnowledgeEntry> = Log::new();
        let errors_log: Log<ErrorEntry> = Log::new();
        let pending = PendingQueue::new();

        let knowledge_writer = knowledge_log.writer(&cap);
        let errors_writer = errors_log.writer(&cap);
        let worker = VerifierWorker::new(
            cap, // la capacidad se MUEVE al worker: nadie más la tiene
            c.verifier,
            knowledge_writer,
            errors_writer,
            pending.clone(),
        );
        Runtime {
            cfg,
            foundations: Arc::new(foundations),
            explorers: c.explorers,
            auditor: c.auditor,
            abstraction: c.abstraction,
            generator: c.generator,
            gate: c.gate,
            worker,
            knowledge: knowledge_log.reader(),
            errors: errors_log.reader(),
            pending,
            structures: Vec::new(),
        }
    }

    /// Re-verifica todo el conocimiento con el auditor. Devuelve lo que ya no se sostiene.
    pub fn audit(&self) -> Vec<Claim> {
        self.knowledge
            .snapshot()
            .into_iter()
            .filter_map(|r| {
                let h = Hypothesis::new(r.value.claim.clone(), Origin::new("audit", 0));
                match self.auditor.verify(&h) {
                    Verdict::Validated(_) => None,
                    _ => Some(r.value.claim),
                }
            })
            .collect()
    }

    pub fn run(&mut self) -> RunSummary {
        let mut reports = Vec::new();
        let mut stop = StopReason::MaxCycles;
        let mut stagnant = 0u64;
        let mut cycles_run = 0;

        for cycle in 1..=self.cfg.max_cycles {
            cycles_run = cycle;
            let prov = Provenance {
                cycle,
                foundations_version: self.foundations.version,
            };
            let know_before = self.knowledge.len();
            let err_before = self.errors.len();

            // 1) Pendientes -> repartidas entre exploradores (orden determinista).
            let n_exp = self.explorers.len().max(1);
            let mut slices: Vec<Vec<_>> = vec![Vec::new(); n_exp];
            let pending_capacity = n_exp.saturating_mul(self.cfg.per_explorer_budget);
            let pending_limit = self.cfg.pending_per_cycle.min(pending_capacity);
            for (i, item) in self.pending.take(pending_limit).into_iter().enumerate() {
                slices[i % n_exp].push(item);
            }

            // 2-3) Exploradores -> canal acotado -> pool de verificadores.
            let counts = Mutex::new(Counts::default());
            let proposed = Mutex::new(0usize);
            {
                let worker = &self.worker;
                let foundations: &Foundations = &self.foundations;
                let structures: &[Structure] = &self.structures;
                let budget = self.cfg.per_explorer_budget;
                let vt = self.cfg.verifier_threads.max(1);
                let (counts, proposed) = (&counts, &proposed);

                thread::scope(|s| {
                    let (tx, rx) = sync_channel::<Hypothesis<Unverified>>(64);
                    let rx = Arc::new(Mutex::new(rx));

                    for _ in 0..vt {
                        let rx = Arc::clone(&rx);
                        s.spawn(move || loop {
                            let msg = rx.lock().unwrap().recv(); // el guard se suelta aquí
                            let Ok(h) = msg else { break };
                            let outcome = worker.process(h, prov);
                            let mut c = counts.lock().unwrap();
                            match outcome {
                                Outcome::Validated => c.validated += 1,
                                Outcome::Refuted => c.refuted += 1,
                                Outcome::Incomplete => c.incomplete += 1,
                                Outcome::Duplicate => c.duplicate += 1,
                            }
                        });
                    }

                    for (ex, slice) in self.explorers.iter_mut().zip(slices.iter()) {
                        let tx = tx.clone();
                        s.spawn(move || {
                            let ctx = ExploreContext {
                                cycle,
                                foundations,
                                structures,
                                pending: slice.as_slice(),
                                budget,
                            };
                            for h in ex.explore(&ctx) {
                                *proposed.lock().unwrap() += 1;
                                if tx.send(h).is_err() {
                                    break;
                                }
                            }
                        });
                    }
                    drop(tx); // los verificadores terminan cuando se cierran todos los emisores
                });
            }
            let counts = counts.into_inner().unwrap();
            let proposed = proposed.into_inner().unwrap();

            // 4) Abstracción -> estructuras para el siguiente ciclo.
            let knowledge: Vec<KnowledgeEntry> = self
                .knowledge
                .snapshot()
                .into_iter()
                .map(|r| r.value)
                .collect();
            let errors: Vec<ErrorEntry> = self
                .errors
                .snapshot()
                .into_iter()
                .map(|r| r.value)
                .collect();
            let patterns = self
                .abstraction
                .distill(&self.foundations, &knowledge, &errors);
            self.structures = self.generator.generate(&self.foundations, &patterns);

            // 6) Auditoría periódica.
            let audit_failed = if self.cfg.audit_every > 0 && cycle % self.cfg.audit_every == 0 {
                self.audit().len()
            } else {
                0
            };

            let report = CycleReport {
                cycle,
                proposed,
                validated: counts.validated,
                refuted: counts.refuted,
                incomplete: counts.incomplete,
                duplicate: counts.duplicate,
                knowledge_total: self.knowledge.len(),
                errors_total: self.errors.len(),
                pending_left: self.pending.len(),
                structures: self.structures.len(),
                audit_failed,
            };
            debug_assert_eq!(self.knowledge.len() - know_before, counts.validated);
            debug_assert_eq!(self.errors.len() - err_before, counts.refuted);

            // 5) Gate humano + estancamiento.
            let decision = self.gate.after_cycle(&report);
            reports.push(report);
            if let Decision::Halt(why) = decision {
                stop = StopReason::Gate(why);
                break;
            }
            if counts.validated == 0 {
                stagnant += 1;
                if stagnant >= self.cfg.stagnation_limit {
                    stop = StopReason::Stagnated(stagnant);
                    break;
                }
            } else {
                stagnant = 0;
            }
        }

        RunSummary {
            cycles_run,
            stop,
            knowledge: self
                .knowledge
                .snapshot()
                .into_iter()
                .map(|r| r.value)
                .collect(),
            errors: self
                .errors
                .snapshot()
                .into_iter()
                .map(|r| r.value)
                .collect(),
            pending_left: self.pending.len(),
            structures: self.structures.clone(),
            audit_failures: self.audit(),
            reports,
        }
    }
}
