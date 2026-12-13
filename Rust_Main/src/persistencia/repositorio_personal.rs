//! Repositorio de técnicos y supervisores.
//!
//! Operaciones sugeridas:
//! - `listar_tecnicos(conn, solo_activos: bool) -> Result<Vec<Tecnico>, ...>`
//! - `listar_supervisores(conn) -> Result<Vec<Supervisor>, ...>`
//! - `insertar_tecnico`, `actualizar_tecnico`, `desactivar_tecnico`
//! - `insertar_supervisor`, `actualizar_supervisor`, `desactivar_supervisor`
//! - `buscar_tecnico(conn, id) -> Result<Option<Tecnico>, ...>`
//!
//! TODO(fase 2):
//! - Mapear el puesto de texto a `Puesto`; si el valor es desconocido, devolver
//!   un error con el valor recibido (no `panic!`).
//! - Normalizar el typo histórico `"Intrumentación"` al leer.
//! - Ordenar por apellidos y nombre.
//! - No registrar correos completos en logs.
//!
//! Los datos semilla deben ser ficticios. No copiar los datos personales que
//! aparecen en el notebook.
