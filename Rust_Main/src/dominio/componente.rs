//! Componente o pieza de una máquina (tabla `componentes`).
//!
//! Campos del notebook: `id_componente`, `codigo_maquina`, `nombre_sistema`,
//! `nombre_pieza`.
//!
//! Decisión recomendada: relacionar por `id_maquina` con clave foránea, no por
//! el texto `codigo_maquina`.
//!
//! TODO(fase 1):
//! - Definir `Componente { id: Option<i64>, id_maquina: i64,
//!   nombre_sistema: Option<String>, nombre_pieza: String }`.
//! - Validar que `nombre_pieza` no esté vacío.
//! - Documentar si un componente puede repetirse dentro de una máquina.
