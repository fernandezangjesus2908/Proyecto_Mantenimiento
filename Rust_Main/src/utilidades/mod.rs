//! Utilidades transversales.
//!
//! No deben depender de `dominio`, `persistencia`, `servicios` ni `interfaz`
//! (evitar ciclos). Solo biblioteca estándar y crates de propósito general.

pub mod errores;
pub mod fechas;
pub mod logging;
