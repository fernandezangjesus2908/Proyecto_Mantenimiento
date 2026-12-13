//! Caso de uso principal: crear, guardar y notificar una orden de trabajo.
//!
//! Secuencia recomendada (fase 3-5):
//! 1. Validar la entrada (máquina, supervisor, técnico, descripción, actividades).
//! 2. Abrir transacción.
//! 3. Obtener fecha/hora local y el siguiente folio de la máquina.
//! 4. Insertar la OT y sus actividades.
//! 5. Generar el PDF en memoria.
//! 6. Escribir el PDF en `datos/ordenes_trabajo/OT_<folio>.pdf`.
//! 7. Actualizar `ruta_pdf` y confirmar la transacción.
//! 8. Enviar el correo (fuera de la transacción). Si falla, la OT queda guardada
//!    con `correo_enviado = 0` y se puede reintentar.
//!
//! La GUI debe poder llamar a `crear_ot` sin bloquearse; usar un hilo y un canal
//! `std::sync::mpsc` para reportar el resultado (fase 6).
//!
//! TODO(fase 3):
//! - Definir `NuevaOt` (datos del formulario) y `ResultadoOt { folio, ruta_pdf,
//!   correo_enviado }`.
//! - Implementar `crear_ot(conn, config, entrada) -> Result<ResultadoOt, ErrorServicio>`.
//! - Implementar `reintentar_correo(conn, config, folio)`.
//! - Implementar `cerrar_ot(conn, folio, horas_reales, materiales, observaciones)`.
//! - Garantizar que un fallo del PDF no deja una OT sin PDF en la base: si el PDF
//!   falla, revertir la transacción.
//! - Probar el flujo completo con base en memoria y una plantilla de PDF real;
//!   el correo se simula (no se envía).
