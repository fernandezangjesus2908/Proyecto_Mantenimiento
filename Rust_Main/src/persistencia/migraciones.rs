//! Migraciones versionadas del esquema.
//!
//! Estrategia recomendada: usar `PRAGMA user_version` como número de versión y
//! aplicar en orden los archivos `migrations/NNNN_*.sql` incluidos con
//! `include_str!`. Cada migración se ejecuta dentro de una transacción; si falla,
//! se revierte y se devuelve error.
//!
//! TODO(fase 2):
//! - Definir `const MIGRACIONES: &[(u32, &str)]` con los `include_str!` de
//!   `migrations/0001_esquema_inicial.sql` y `0002_datos_semilla.sql`.
//! - Implementar `aplicar(conn: &mut Connection) -> Result<(), ErrorPersistencia>`:
//!   leer `PRAGMA user_version`, ejecutar solo las migraciones pendientes,
//!   actualizar la versión y confirmar la transacción.
//! - Implementar `version_actual(conn) -> Result<u32, ...>`.
//! - Probar: base nueva aplica todo; aplicar dos veces no duplica datos; una
//!   migración inválida no deja cambios parciales.
//!
//! Nota: no se usa la crate `refinery` para mantener el control explícito y
//! evitar otra dependencia. Si el equipo prefiere una librería, documentarlo.
