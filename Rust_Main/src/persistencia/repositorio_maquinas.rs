//! Repositorio de máquinas y componentes.
//!
//! Operaciones sugeridas:
//! - `listar_activas(conn) -> Result<Vec<Maquina>, ErrorPersistencia>`
//! - `buscar_por_codigo(conn, codigo: &str) -> Result<Option<Maquina>, ...>`
//! - `insertar(conn, &Maquina) -> Result<i64, ...>`
//! - `actualizar(conn, &Maquina) -> Result<(), ...>`
//! - `desactivar(conn, id: i64) -> Result<(), ...>` (baja lógica)
//! - `listar_componentes(conn, id_maquina) -> Result<Vec<Componente>, ...>`
//! - `insertar_componente(conn, &Componente) -> Result<i64, ...>`
//!
//! TODO(fase 2):
//! - Implementar el mapeo fila -> entidad con `row.get`.
//! - Ordenar por `codigo` para que los combos de la GUI sean estables.
//! - Devolver `Option` en búsquedas por código; no convertir "no existe" en
//!   error.
//! - Añadir pruebas con una base en memoria.
//!
//! SQL de referencia: ver el DDL recomendado en la guía, sección "Modelo de
//! datos". No crear tablas desde este archivo.
