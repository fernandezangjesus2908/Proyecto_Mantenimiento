//! Casos de uso y servicios de aplicación.
//!
//! Un servicio coordina dominio + persistencia + infraestructura (PDF, correo,
//! archivos). La GUI llama a estos servicios; nunca ejecuta SQL ni construye
//! correos directamente.
//!
//! Orden recomendado de implementación: `folios` -> `ordenes_trabajo` ->
//! `generador_pdf` -> `correo` -> `exportacion_csv`.

pub mod correo;
pub mod exportacion_csv;
pub mod folios;
pub mod generador_pdf;
pub mod ordenes_trabajo;
