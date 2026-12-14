//! Stores append-only en memoria.
//!
//! * Lectura: cualquiera (`LogReader`).
//! * Escritura: solo con `&VerifierCap` (`Log::writer`, `PendingQueue::push`).
//! * No existe API para borrar ni modificar registros.
//!
//! Para producción, implementar el mismo contrato sobre sqlite/rocksdb/sled
//! conservando: contenido direccionado por hash, procedencia y snapshots.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, RwLock};

use emerge_core::{Id, PendingItem, Provenance, VerifierCap};

/// Registro inmutable con procedencia.
#[derive(Clone, Debug)]
pub struct Record<T> {
    pub seq: u64,
    pub id: Id,
    pub prov: Provenance,
    pub value: T,
}

struct Inner<T> {
    records: Vec<Record<T>>,
    ids: HashSet<Id>,
}

/// Log append-only. Quien lo crea (el runtime) decide a quién reparte lectores y escritores.
pub struct Log<T> {
    inner: Arc<RwLock<Inner<T>>>,
}

impl<T> Log<T> {
    pub fn new() -> Self {
        Log {
            inner: Arc::new(RwLock::new(Inner {
                records: Vec::new(),
                ids: HashSet::new(),
            })),
        }
    }

    pub fn reader(&self) -> LogReader<T> {
        LogReader {
            inner: Arc::clone(&self.inner),
        }
    }

    /// Exige la capacidad del verificador para entregar un escritor.
    pub fn writer(&self, _cap: &VerifierCap) -> LogWriter<T> {
        LogWriter {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl<T> Default for Log<T> {
    fn default() -> Self {
        Self::new()
    }
}

pub struct LogReader<T> {
    inner: Arc<RwLock<Inner<T>>>,
}

impl<T> Clone for LogReader<T> {
    fn clone(&self) -> Self {
        LogReader {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl<T: Clone> LogReader<T> {
    pub fn len(&self) -> usize {
        self.inner.read().unwrap().records.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn contains(&self, id: Id) -> bool {
        self.inner.read().unwrap().ids.contains(&id)
    }
    /// Copia consistente de todos los registros en este instante.
    pub fn snapshot(&self) -> Vec<Record<T>> {
        self.inner.read().unwrap().records.clone()
    }
}

pub struct LogWriter<T> {
    inner: Arc<RwLock<Inner<T>>>,
}

impl<T> LogWriter<T> {
    /// Añade un registro. Devuelve `None` si ese `id` ya existe (deduplicación por contenido).
    pub fn append(&self, id: Id, prov: Provenance, value: T) -> Option<u64> {
        let mut g = self.inner.write().unwrap();
        if !g.ids.insert(id) {
            return None;
        }
        let seq = g.records.len() as u64;
        g.records.push(Record {
            seq,
            id,
            prov,
            value,
        });
        Some(seq)
    }
}

/// Cola de investigación pendiente. Se alimenta con la capacidad del verificador y
/// la drena el planificador (runtime), nunca los exploradores directamente.
#[derive(Clone)]
pub struct PendingQueue {
    items: Arc<Mutex<Vec<PendingItem>>>,
}

impl PendingQueue {
    pub fn new() -> Self {
        PendingQueue {
            items: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Encola. Ignora duplicados que sigan en cola.
    pub fn push(&self, _cap: &VerifierCap, item: PendingItem) -> bool {
        let mut g = self.items.lock().unwrap();
        if g.iter().any(|i| i.claim == item.claim) {
            return false;
        }
        g.push(item);
        true
    }

    /// Saca hasta `n` elementos, los de mayor prioridad primero.
    pub fn take(&self, n: usize) -> Vec<PendingItem> {
        let mut g = self.items.lock().unwrap();
        // Prioridad desc; desempate determinista por contenido (no por orden de llegada,
        // que depende de la carrera entre hilos verificadores).
        g.sort_by(|a, b| {
            b.gap
                .priority
                .cmp(&a.gap.priority)
                .then_with(|| a.claim.family.cmp(&b.claim.family))
                .then_with(|| a.claim.params.cmp(&b.claim.params))
        });
        let n = n.min(g.len());
        g.drain(..n).collect()
    }

    pub fn len(&self) -> usize {
        self.items.lock().unwrap().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Default for PendingQueue {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emerge_core::{Claim, Gap};

    fn prov() -> Provenance {
        Provenance {
            cycle: 1,
            foundations_version: 1,
        }
    }

    #[test]
    fn log_is_append_only_and_dedups() {
        let cap = VerifierCap::mint();
        let log: Log<u32> = Log::new();
        let w = log.writer(&cap);
        let r = log.reader();
        assert_eq!(w.append(Id(1), prov(), 10), Some(0));
        assert_eq!(w.append(Id(1), prov(), 99), None); // duplicado
        assert_eq!(w.append(Id(2), prov(), 20), Some(1));
        assert_eq!(r.len(), 2);
        assert_eq!(r.snapshot()[0].value, 10);
    }

    #[test]
    fn pending_takes_highest_priority_first() {
        let cap = VerifierCap::mint();
        let q = PendingQueue::new();
        let mk = |m, p| PendingItem {
            claim: Claim::quad_prime(1, m),
            gap: Gap {
                missing: "x".into(),
                priority: p,
            },
        };
        q.push(&cap, mk(1, 1));
        q.push(&cap, mk(2, 9));
        q.push(&cap, mk(3, 5));
        assert!(!q.push(&cap, mk(3, 5))); // duplicado en cola
        let got = q.take(2);
        assert_eq!(got[0].gap.priority, 9);
        assert_eq!(got[1].gap.priority, 5);
        assert_eq!(q.len(), 1);
    }
}
