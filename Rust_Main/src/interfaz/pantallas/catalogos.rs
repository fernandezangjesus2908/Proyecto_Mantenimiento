//! Pantalla "Catálogos".
//!
//! Agrupa el mantenimiento de datos maestros:
//! - Máquinas y componentes.
//! - Técnicos y supervisores.
//! - Catálogo de tareas y planes por máquina.
//! - Almacén general.
//!
//! TODO(fase 6):
//! - Usar pestañas (`ui.selectable_label` o `egui::TabBar` si está disponible).
//! - Formularios de alta/edición con validación y confirmación de baja lógica.
//! - No permitir borrar una máquina con OTs asociadas; ofrecer desactivarla.
//! - Refrescar los combos de "Nueva OT" después de cada cambio.
//! - Mostrar `stock_bajo` con un color de advertencia.
