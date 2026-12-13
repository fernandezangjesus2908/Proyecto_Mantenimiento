//! Persistencia en SQLite.
//!
//! Reglas de la capa:
//! - Ningún SQL fuera de esta carpeta.
//! - Los repositorios reciben `&rusqlite::Connection`; no abren conexiones por
//!   su cuenta.
//! - Los errores de SQLite se convierten a `ErrorPersistencia` con contexto
//!   (consulta, tabla), nunca se ignoran.
//! - Las operaciones que tocan varias tablas van en una transacción.
//!
//! La base de datos es un archivo local (`datos/mantenimiento_preventivo.db`).
//! La aplicación es de escritorio y de un solo usuario; no se necesita un pool.

pub mod conexion;
pub mod migraciones;
pub mod repositorio_almacen;
pub mod repositorio_maquinas;
pub mod repositorio_ots;
pub mod repositorio_personal;
pub mod repositorio_planes;
