//! Errores del proyecto.
//!
//! Estrategia:
//! - Un enum `thiserror` por capa: `ErrorDominio`, `ErrorPersistencia`,
//!   `ErrorServicio`, `ErrorConfiguracion`, `ErrorPdf`, `ErrorCorreo`.
//! - `anyhow::Result` solo en `main.rs` y en la frontera de la GUI, para añadir
//!   contexto y mostrar un mensaje al usuario.
//! - Mensajes en español, con la acción que falló y el dato relevante (sin
//!   secretos).
//!
//! TODO(fase 1):
//! - Definir los enums y sus variantes principales.
//! - Implementar `From<rusqlite::Error> for ErrorPersistencia`.
//! - Implementar `From<ErrorPersistencia> for ErrorServicio` y conversiones
//!   equivalentes.
//! - Evitar `Box<dyn Error>` en APIs públicas: dificulta el manejo por la GUI.
//! - No incluir la contraseña SMTP ni el cuerpo del correo en `Display`.
