//! Punto de entrada del ejecutable de escritorio.
//!
//! Responsabilidad:
//! - Cargar `.env` y la configuración.
//! - Inicializar el logging.
//! - Abrir la base de datos y aplicar migraciones.
//! - Arrancar la interfaz egui/eframe.
//!
//! La implementación se hace siguiendo `docs/GUIA_IMPLEMENTACION_RUST.md`
//! (fase 6). Por ahora solo se comprueba que el crate arranca.

fn main() {
    // TODO(fase 6): sustituir este mensaje por el arranque real de la GUI.
    // 1. dotenvy::dotenv().ok();
    // 2. configuracion::AppConfig::from_env()?;
    // 3. utilidades::logging::inicializar(&config);
    // 4. persistencia::conexion::abrir(&config.ruta_db)?;
    // 5. interfaz::app::ejecutar(config)?;
    println!(
        "Rust_Main: esqueleto listo. Consulta docs/GUIA_IMPLEMENTACION_RUST.md \
         antes de implementar la lógica."
    );
}
