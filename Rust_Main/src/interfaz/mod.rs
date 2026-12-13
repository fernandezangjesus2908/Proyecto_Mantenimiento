//! Interfaz de escritorio con egui/eframe.
//!
//! La GUI es una capa fina: mantiene el estado del formulario, llama a los
//! servicios y muestra resultados/errores. No ejecuta SQL ni construye PDFs.
//!
//! Alternativa documentada: Tauri (webview + backend Rust). Se elige egui porque
//! el notebook ya era una aplicación de escritorio y egui evita añadir Node.js.
//!
//! TODO(fase 6):
//! - Definir `Pantalla` (`NuevaOt`, `Historial`, `Catalogos`, `Configuracion`).
//! - Definir `App` con la conexión, la configuración, la pantalla activa, el
//!   estado del formulario y un canal para resultados de hilos.
//! - Implementar `eframe::App::update` y el menú lateral.
//! - Cargar catálogos al iniciar y tras modificar datos.
//! - Mostrar errores en un panel persistente, no solo en `stderr`.

pub mod app;
pub mod pantallas;
