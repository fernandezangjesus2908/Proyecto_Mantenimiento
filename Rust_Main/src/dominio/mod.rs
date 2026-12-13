//! Entidades y reglas de negocio del GMAO.
//!
//! Esta capa no conoce SQLite, PDF, correo ni egui. Solo describe los datos y
//! las invariantes que deben cumplirse siempre. Si una regla depende de la base
//! de datos o de la red, va en `servicios`.
//!
//! Convenciones:
//! - Nombres de tipos y campos en español, como el notebook original.
//! - Fechas con `chrono`; horas y cantidades con `f64` cuando puedan ser
//!   decimales.
//! - Errores de validación con `thiserror` (ver `utilidades::errores`).

pub mod almacen;
pub mod catalogos;
pub mod componente;
pub mod maquina;
pub mod orden_trabajo;
pub mod personal;
pub mod plan_mantenimiento;
pub mod tarea;
