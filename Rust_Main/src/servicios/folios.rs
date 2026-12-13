//! Formato y generación de folios de orden de trabajo.
//!
//! Formato único recomendado:
//!
//! ```text
//! OT-<CODIGO_MAQUINA>-<AAAAMMDD>-<NNN>
//! Ejemplo: OT-SER-02-20261207-001
//! ```
//!
//! Reglas:
//! - `CODIGO_MAQUINA` tal como está en la tabla `maquinas` (mayúsculas).
//! - `AAAAMMDD` es la fecha local en la zona configurada (America/Mazatlan).
//! - `NNN` empieza en 001 y se reinicia cada día para cada máquina.
//! - La secuencia se obtiene de `secuencias_folio` dentro de la transacción de
//!   la OT; este módulo formatea, no consulta la base.
//!
//! TODO(fase 3):
//! - Definir `const PREFIJO: &str = "OT"`.
//! - Implementar `formatear(codigo_maquina: &str, fecha: NaiveDate, secuencia: u32)
//!   -> Result<String, ErrorFolio>`; validar secuencia entre 1 y 999.
//! - Implementar `parsear(folio: &str) -> Result<PartesFolio, ErrorFolio>` para
//!   importar datos históricos.
//! - Probar: formato exacto, secuencia 1 -> `001`, 999 válido, 1000 error,
//!   código con guiones (`SER-02`) no se confunde con el separador.
//! - No usar un contador global en memoria: se pierde al cerrar la aplicación.
