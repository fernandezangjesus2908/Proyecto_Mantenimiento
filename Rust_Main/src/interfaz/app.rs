//! Aplicación egui y arranque de la ventana.
//!
//! TODO(fase 6):
//! - Implementar `ejecutar(config: AppConfig) -> anyhow::Result<()>` con
//!   `eframe::run_native`, título "Sistema GMAO - Mantenimiento Preventivo" y
//!   tamaño inicial 1100x750.
//! - Implementar `App::new(cc, config)`: abrir conexión, aplicar migraciones,
//!   cargar catálogos y preparar el formulario.
//! - Implementar `eframe::App for App`:
//!   - `update`: barra superior, menú lateral y pantalla activa.
//!   - Procesar mensajes del canal de trabajos en segundo plano.
//!   - Mostrar un spinner mientras se genera PDF/envía correo.
//! - Definir `MensajeTrabajo` (`OtCreada`, `Error`, `CorreoEnviado`, ...).
//! - Cerrar la conexión ordenadamente al salir (drop).
//! - No bloquear el hilo de UI con SMTP ni con la generación de PDF.
//!
//! La conexión SQLite no es `Sync`; si se usa un hilo, abrir una conexión nueva
//! dentro del hilo o protegerla con `Mutex` y pasar solo datos simples.
