use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};

/// Identificador por contenido (content-addressed).
///
/// OJO: `DefaultHasher` es determinista pero NO es criptográfico ni estable
/// entre versiones de Rust. Para persistencia real, sustituir por BLAKE3/SHA-256.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(pub u64);

impl Id {
    pub fn of<T: Hash + ?Sized>(value: &T) -> Id {
        let mut h = DefaultHasher::new();
        value.hash(&mut h);
        Id(h.finish())
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

