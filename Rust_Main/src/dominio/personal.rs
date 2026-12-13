//! Técnicos y supervisores (tablas `tecnicos` y `supervisores`).
//!
//! Campos del notebook:
//! - Técnico: `id_tecnico`, `nombre`, `apellidos`, `puesto`, `correo`.
//! - Supervisor: `id_supervisor`, `nombre`, `apellidos`, `departamento`, `correo`.
//!
//! TODO(fase 1):
//! - Definir `Tecnico` y `Supervisor` con `id: Option<i64>` y `activo: bool`.
//! - Definir `Puesto` como enum (`Electricista`, `Mecanico`, `Instrumentacion`,
//!   `NeumaticaRefrigeracion`) y centralizar la conversión desde el texto de la
//!   base. Corregir el typo original `"Intrumentación"` al leer datos viejos.
//! - Implementar `nombre_completo()` y `etiqueta_combo()` (`"id - apellidos nombre"`).
//! - Validar correo de forma básica (contiene `@` y un punto después), sin
//!   pretender validación RFC completa.
//! - No incluir datos personales reales en pruebas ni en datos semilla.
