//! Configuración de la aplicación, cargada desde variables de entorno.
//!
//! Responsabilidad:
//! - Leer `.env` con `dotenvy` (sin fallar si no existe).
//! - Validar rutas y valores obligatorios una sola vez al arrancar.
//! - Exponer una estructura inmutable al resto del programa.
//!
//! Variables: ver `.env.example`. Ninguna credencial debe tener valor por
//! defecto ni escribirse en logs.
//!
//! TODO(fase 1):
//! - Definir `AppConfig` con: zona_horaria (chrono_tz::Tz), ruta_db, ruta_pdfs,
//!   ruta_logo, smtp (host, puerto, usuario, password, remitente) y
//!   correo_pruebas opcional.
//! - Implementar `AppConfig::from_env() -> Result<AppConfig, ErrorConfiguracion>`.
//! - Crear directorios de datos si no existen (`create_dir_all`).
//! - Validar que el puerto SMTP sea numérico y que la zona horaria exista.
//! - Añadir una prueba unitaria con variables de entorno controladas.
