//! Plan de mantenimiento preventivo por máquina (tabla `plan_mantenimiento`).
//!
//! Campos del notebook: `id_plan`, `codigo_maquina`, `tarea`, `frecuencia`
//! (texto `"Dias"`).
//!
//! Decisión recomendada: sustituir `frecuencia TEXT` por `frecuencia_dias
//! INTEGER` (> 0). Si se necesitan frecuencias por horas o por condición, añadir
//! un enum `UnidadFrecuencia` en lugar de texto libre.
//!
//! TODO(fase 1):
//! - Definir `PlanMantenimiento { id: Option<i64>, id_maquina: i64,
//!   id_tarea: i64, frecuencia_dias: u32, activo: bool }`.
//! - Implementar `esta_vencido(ultima_ejecucion: Option<NaiveDate>, hoy: NaiveDate) -> bool`.
//! - Documentar que el plan no genera OT automáticamente en la primera versión;
//!   la GUI solo sugiere tareas (ver notebook, celdas 46-47).
