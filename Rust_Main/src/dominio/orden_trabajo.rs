//! Orden de trabajo (OT): entidad central del sistema.
//!
//! Sustituye a la tabla `historial_ots` del notebook y unifica las tres formas
//! de folio que aparecían en el código original.
//!
//! Campos mínimos (ver DDL recomendado en la guía):
//! folio, id_maquina, tipo_mantenimiento, departamento_solicitante,
//! id_supervisor, id_tecnico_recibio, realizado_por_tipo, realizado_por,
//! descripcion_trabajo, observaciones, materiales, horas_hombre_estimadas,
//! horas_hombre_reales, fecha_creacion, fecha_ejecucion, estado, ruta_pdf,
//! correo_enviado.
//!
//! TODO(fase 1):
//! - Definir `TipoMantenimiento` (`Preventivo`, `Correctivo`, `Predictivo`) con
//!   `as_str()` y `FromStr`, y `EstadoOt` (`Abierta`, `EnProceso`, `Cerrada`,
//!   `Cancelada`) con transiciones válidas.
//! - Definir `TipoEjecutor` (`Interno`, `Externo`).
//! - Definir `ActividadOt { orden: u32, descripcion: String, completada: bool }`.
//! - Definir `OrdenTrabajo` con los campos anteriores; `folio` como `String`
//!   porque el formato incluye código y fecha.
//! - Implementar validaciones: descripción no vacía, horas >= 0, folio con el
//!   formato `OT-<CODIGO>-<AAAAMMDD>-<NNN>`, y que una OT cerrada no vuelva a
//!   abrirse sin justificación.
//! - Implementar `resumen_para_pdf()` si se necesita una vista previa.
//!
//! No implementar aquí el envío de correo ni el guardado: eso pertenece a
//! `servicios::ordenes_trabajo`.
