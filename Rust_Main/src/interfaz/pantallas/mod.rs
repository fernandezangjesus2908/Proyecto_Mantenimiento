//! Pantallas de la interfaz.
//!
//! Cada pantalla es un módulo con su propio estado y su función `ui`. La pantalla
//! no conoce la conexión: recibe los datos ya cargados y devuelve acciones
//! (`AccionNuevaOt`, `AccionHistorial`, ...) que `app.rs` ejecuta.

pub mod catalogos;
pub mod historial;
pub mod nueva_ot;
