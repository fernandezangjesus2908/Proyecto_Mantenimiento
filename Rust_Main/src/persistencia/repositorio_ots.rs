//! Repositorio de órdenes de trabajo, actividades y secuencias de folio.
//!
//! Operaciones sugeridas:
//! - `insertar(conn, &OrdenTrabajo) -> Result<(), ErrorPersistencia>`
//! - `actualizar_estado(conn, folio, EstadoOt, fecha_ejecucion) -> Result<(), ...>`
//! - `buscar(conn, folio) -> Result<Option<OrdenTrabajo>, ...>`
//! - `listar(conn, filtro: FiltroOt) -> Result<Vec<OrdenTrabajo>, ...>`
//! - `insertar_actividades(conn, folio, &[ActividadOt]) -> Result<(), ...>`
//! - `listar_actividades(conn, folio) -> Result<Vec<ActividadOt>, ...>`
//! - `siguiente_folio(conn, codigo_maquina, fecha) -> Result<String, ...>`
//!
//! `siguiente_folio` debe ejecutarse en la MISMA transacción que el INSERT de la
//! OT. SQL recomendado para la secuencia diaria por máquina:
//!
//! ```sql
//! INSERT INTO secuencias_folio (codigo_maquina, fecha, ultimo)
//! VALUES (?1, ?2, 1)
//! ON CONFLICT(codigo_maquina, fecha) DO UPDATE SET ultimo = ultimo + 1
//! RETURNING ultimo;
//! ```
//!
//! TODO(fase 2):
//! - Implementar el mapeo completo fila -> `OrdenTrabajo`, incluyendo enums.
//! - Implementar filtros por máquina, estado y rango de fechas con parámetros
//!   enlazados (nunca concatenar SQL).
//! - Devolver las OTs más recientes primero.
//! - Probar concurrencia básica: dos llamadas seguidas generan folios distintos.
//! - No guardar rutas absolutas del equipo en `ruta_pdf`; guardar rutas relativas
//!   a la raíz del crate.
