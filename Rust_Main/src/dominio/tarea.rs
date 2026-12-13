//! Tarea del catálogo maestro (tabla `catalogo_tareas`).
//!
//! Campos del notebook: `id_tarea`, `nombre_tarea`, `descripcion`, `tipo`.
//!
//! TODO(fase 1):
//! - Definir `TareaCatalogo { id: Option<i64>, nombre: String,
//!   descripcion: Option<String>, tipo: Option<String> }`.
//! - Validar nombre no vacío y único (la unicidad se garantiza en SQLite).
//! - Aclarar en la documentación la diferencia entre una tarea de catálogo y
//!   una actividad concreta de una OT (ver `orden_trabajo::ActividadOt`).
