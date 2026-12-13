//! Repositorio del almacén general.
//!
//! Operaciones sugeridas:
//! - `listar(conn) -> Result<Vec<ArticuloAlmacen>, ...>`
//! - `listar_stock_bajo(conn) -> Result<Vec<ArticuloAlmacen>, ...>`
//! - `buscar_por_codigo(conn, codigo) -> Result<Option<ArticuloAlmacen>, ...>`
//! - `insertar`, `actualizar`, `ajustar_stock(conn, id, delta: f64)`
//!
//! TODO(fase 2):
//! - Implementar `ajustar_stock` dentro de una transacción y comprobar que el
//!   stock resultante no sea negativo.
//! - Traducir `CHECK` violations a errores de negocio.
//! - Documentar la unidad de medida en la interfaz para evitar confusiones
//!   (L, KG, PZA, BOTE).
//! - No implementar aquí el consumo automático al cerrar una OT; esa decisión
//!   pertenece a `servicios::ordenes_trabajo`.
