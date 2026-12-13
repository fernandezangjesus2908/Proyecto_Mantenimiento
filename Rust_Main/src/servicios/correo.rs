//! Envío de la OT por correo con `lettre`.
//!
//! Configuración: `APP_SMTP_*` y `APP_CORREO_REMITENTE` (ver `.env.example`).
//! Gmail requiere contraseña de aplicación; no usar la contraseña normal.
//!
//! TODO(fase 5):
//! - Definir `Destinatario { nombre: String, correo: String }` y
//!   `MensajeOt { para: Destinatario, asunto: String, cuerpo: String,
//!   adjunto_pdf: Vec<u8>, nombre_adjunto: String }`.
//! - Implementar `construir_mensaje(&MensajeOt, &ConfigSmtp) -> Result<Message, ErrorCorreo>`
//!   separado de `enviar`, para poder probar sin red.
//! - Implementar `enviar(&MensajeOt, &ConfigSmtp) -> Result<(), ErrorCorreo>` con
//!   `SmtpTransport::relay(host)?.port(puerto).credentials(...).build()`.
//! - Habilitar STARTTLS y validar el certificado (no desactivar TLS).
//! - Si `APP_CORREO_PRUEBAS` está definido, redirigir ahí y prefijar el asunto
//!   con `[PRUEBA]`.
//! - Adjuntar el PDF con el tipo MIME `application/pdf`.
//! - Registrar en el log el folio y el dominio del destinatario, nunca el
//!   correo completo ni la contraseña.
//! - No enviar correo en pruebas automatizadas: probar solo `construir_mensaje`
//!   y el manejo de errores.
//!
//! Advertencia de seguridad: el notebook contiene credenciales expuestas. Hay
//! que revocarlas y generar otras; no copiarlas a este proyecto.
