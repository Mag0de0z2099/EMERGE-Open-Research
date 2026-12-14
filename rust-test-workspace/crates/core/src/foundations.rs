/// Fundamentos: axiomas y parámetros base del dominio.
///
/// Son una instantánea inmutable con `version`. Los componentes la comparten con
/// `Arc<Foundations>`; cambiarla implica crear otra versión (enmienda), que en el
/// diseño final debe pasar por revisión humana. Cada registro guarda la versión
/// con la que se produjo (ver `Provenance`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Foundations {
    pub version: u32,
    /// Cota superior del parámetro `k` del dominio de juguete.
    pub k_max: u64,
    pub axioms: Vec<String>,
}

impl Foundations {
    pub fn toy() -> Self {
        Foundations {
            version: 1,
            k_max: 100,
            axioms: vec![
                "n, k, m son enteros naturales".into(),
                "p es primo si p > 1 y solo es divisible por 1 y por p".into(),
            ],
        }
    }

    /// Crea una nueva versión (no muta la anterior).
    pub fn amended(&self, k_max: u64, note: impl Into<String>) -> Option<Foundations> {
        let version = self.version.checked_add(1)?;
        let mut axioms = self.axioms.clone();
        axioms.push(format!("enmienda v{}: {}", version, note.into()));
        Some(Foundations {
            version,
            k_max,
            axioms,
        })
    }
}
