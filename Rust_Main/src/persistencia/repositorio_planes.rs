//! Repositorio de catálogo de tareas y planes de mantenimiento.
//!
//! Operaciones sugeridas:
//! - `listar_tareas(conn) -> Result<Vec<TareaCatalogo>, ...>`
//! - `insertar_tarea(conn, &TareaCatalogo) -> Result<i64, ...>`
//! - `listar_planes_por_maquina(conn, id_maquina) -> Result<Vec<PlanMantenimiento>, ...>`
//! - `insertar_plan`, `actualizar_plan`, `desactivar_plan`
//! - `tareas_sugeridas(conn, id_maquina) -> Result<Vec<TareaCatalogo>, ...>`
//!
//! TODO(fase 2):
//! - Respetar la unicidad `(id_maquina, id_tarea)` y traducir la violación a un
//!   error de negocio claro ("la tarea ya está asignada a la máquina").
//! - Validar `frecuencia_dias > 0` antes de ejecutar SQL.
//! - Ordenar por `nombre_tarea`.
