//! Almacén general: refacciones e insumos (tabla `almacen_general`).
//!
//! Campos del notebook: `id_articulo`, `codigo`, `descripcion`, `tipo`
//! (`Refacción` | `Insumo`), `unidad_medida` (`PZA` | `L` | `KG` | `BOTE`),
//! `stock_actual`, `stock_minimo`.
//!
//! TODO(fase 1):
//! - Definir `TipoArticulo` y `UnidadMedida` como enums con `as_str()`/`FromStr`.
//! - Definir `ArticuloAlmacen`.
//! - Implementar `stock_bajo() -> bool` (`stock_actual <= stock_minimo`).
//! - Validar stock no negativo y código no vacío si está presente.
//! - Decidir si el descuento de stock al cerrar una OT es automático o manual;
//!   documentarlo en la guía y en la bitácora antes de implementarlo.
