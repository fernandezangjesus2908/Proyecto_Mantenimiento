//! Apertura y configuración de la conexión SQLite.
//!
//! TODO(fase 2):
//! - Implementar `abrir(ruta: &Path) -> Result<Connection, ErrorPersistencia>`:
//!   crear el directorio padre, abrir con `rusqlite::Connection::open`, y
//!   ejecutar los PRAGMA.
//! - PRAGMA obligatorios:
//!   `foreign_keys = ON`, `journal_mode = WAL`, `busy_timeout = 5000`,
//!   `synchronous = NORMAL`.
//! - Implementar `abrir_en_memoria()` para pruebas de integración.
//! - Aplicar `migraciones::aplicar(&conn)` antes de devolver la conexión.
//! - No usar `unwrap()`/`expect()` en código de producción.
//!
//! Pista: `Connection::pragma_update(None, "foreign_keys", "ON")` y
//! `conn.pragma_update_and_check` cuando haga falta verificar el valor.
