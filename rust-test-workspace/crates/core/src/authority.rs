/// Capacidad de escritura del verificador.
///
/// Sin una `&VerifierCap` no se puede:
///   * convertir una `Hypothesis<Unverified>` en `Hypothesis<Validated>`,
///   * obtener un `LogWriter` de los stores,
///   * encolar investigación pendiente.
///
/// Los exploradores nunca la reciben, así que no pueden fabricar validaciones.
///
/// LIMITACIÓN HONESTA: la privacidad de Rust es por crate y `mint` es `pub`.
/// Esto protege contra errores y contra código honesto, no contra código hostil
/// dentro del mismo proceso. El aislamiento real requiere una frontera de proceso
/// o sandbox (p. ej. wasmtime) donde solo el proceso del verificador tenga
/// credenciales de escritura. Ver README.
#[derive(Debug)]
pub struct VerifierCap {
    _private: (),
}

impl VerifierCap {
    /// Solo debe llamarse en la raíz de composición (el runtime), una vez.
    pub fn mint() -> Self {
        VerifierCap { _private: () }
    }
}

