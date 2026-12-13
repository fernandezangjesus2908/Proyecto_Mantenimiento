//! Pantalla "Nueva orden de trabajo".
//!
//! Replica los campos de la GUI del notebook (celda 53):
//! - Máquina (combo `codigo - nombre`).
//! - Tipo de mantenimiento (Preventivo / Correctivo / Predictivo).
//! - Departamento solicitante (Producción, Mantenimiento, Calidad, Ingeniería,
//!   Seguridad, Operaciones).
//! - Supervisor (combo `id - apellidos nombre`).
//! - Recibió (técnico).
//! - Realizó: Interno / Externo; personal según la selección.
//! - Actividades sugeridas según el nombre de la máquina (checkboxes).
//! - Observaciones y descripción del trabajo.
//! - Botones "Generar OT (PDF)" y "Limpiar".
//!
//! TODO(fase 6):
//! - Definir `EstadoFormulario` con los campos y `Default`.
//! - Al cambiar la máquina, recalcular actividades desde
//!   `dominio::catalogos::procedimientos_para`.
//! - Al cambiar "recibió", filtrar el personal interno por el puesto del técnico
//!   usando `areas_tecnicos`/`equipo_interno_para`.
//! - Validar antes de enviar: máquina, supervisor, técnico, descripción no vacía
//!   y al menos una actividad (o justificar por qué no).
//! - Deshabilitar el botón mientras hay una operación en curso.
//! - Mostrar el folio y la ruta del PDF al terminar.
//! - Implementar "Limpiar" sin borrar la máquina seleccionada (comodidad).
//! - No usar `unwrap()` al convertir selecciones de combos.
