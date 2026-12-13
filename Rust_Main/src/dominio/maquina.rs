//! Máquina o equipo mantenible (tabla `maquinas`).
//!
//! Campos del notebook: `id_maquina`, `codigo`, `nombre`, `ubicacion`.
//!
//! TODO(fase 1):
//! - Definir `Maquina { id: Option<i64>, codigo: String, nombre: String,
//!   ubicacion: String, activa: bool }`.
//! - Implementar `Maquina::nueva(codigo, nombre, ubicacion)` con validación:
//!   código no vacío, sin espacios, en mayúsculas (ej. `SER-02`).
//! - Implementar `nombre_para_combo()` que devuelva `"CODIGO - nombre"`, formato
//!   usado por la GUI del notebook.
//! - Derivar `Debug`, `Clone`, `PartialEq`, `Serialize`, `Deserialize`.

/// Descripción corta de la capa, usada por la prueba de integración del
/// esqueleto. Se puede eliminar cuando existan entidades reales.
/// -  &str: texto prestado, sirve para literales como "SER-01".
// - Result<Self, ErrorMaquina>: devuelve éxito (Ok) o error (Err).
// - Self: significa Maquina.
// - return Err(...): sale inmediatamente con el error.
// - Ok(Self { ... }): construye la máquina si todo pasó.
///
pub const fn descripcion_de_la_capa() -> &'static str {
    "Entidades y reglas de negocio sin dependencias de E/S"
}
//Ver mas a fondo que es esto
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maquina {
    pub id: Option<i64>, //El id aun no puede existir
    pub codigo: String,
    pub nombre: String,
    pub ubicacion: Option<String>,
}

impl Maquina {
    pub fn nueva(codigo: &str, nombre: &str) -> Result<Self, ErrorMaquina> {}
}
