//! Biblioteca del sistema GMAO de mantenimiento preventivo.
//!
//! Este archivo es el mapa de módulos del proyecto. Cada carpeta y cada archivo
//! `.rs` existen para que rust-analyzer los analice y ofrezca autocompletado
//! desde el primer día, aunque todavía no tengan implementación.
//!
//! Regla: todo archivo nuevo debe declararse aquí (o en el `mod.rs` de su
//! carpeta). Un `.rs` que no cuelga del árbol de módulos no recibe asistencia
//! del compilador ni de rust-analyzer.
//!
//! Capas (de dentro hacia fuera):
//!
//! 1. [`dominio`]: entidades y reglas sin dependencias de E/S.
//! 2. [`persistencia`]: SQLite, migraciones y repositorios.
//! 3. [`servicios`]: casos de uso que combinan dominio y persistencia.
//! 4. [`interfaz`]: GUI de escritorio con egui/eframe.
//! 5. [`utilidades`]: fechas, errores y logs transversales.
//!
//! La configuración del proceso vive en [`configuracion`].

pub mod configuracion;
pub mod dominio;
pub mod interfaz;
pub mod persistencia;
pub mod servicios;
pub mod utilidades;
