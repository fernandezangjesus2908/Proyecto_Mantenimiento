//! Inicialización de logs con `tracing`.
//!
//! TODO(fase 1):
//! - Implementar `inicializar(nivel: &str)` usando
//!   `tracing_subscriber::fmt().with_env_filter(EnvFilter::try_from_default_env()
//!   .unwrap_or_else(|_| EnvFilter::new(nivel)))`.
//! - Escribir a stderr; si más adelante se necesita archivo, añadir
//!   `tracing-appender` (nueva dependencia, documentarla).
//! - Llamar una sola vez al inicio; si se llama dos veces, no entrar en pánico
//!   (usar `try_init` y registrar el fallo).
//! - Niveles recomendados: `info` para el arranque, `debug` para SQL y rutas,
//!   `warn` para logo faltante o correo fallido.
//! - Nunca registrar credenciales, tokens ni cuerpos de correo completos.
