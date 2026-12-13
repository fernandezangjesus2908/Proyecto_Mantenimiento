//! Generación del PDF de la orden de trabajo con `printpdf`.
//!
//! Replica el formato del notebook (celda 57):
//! - A4 vertical, márgenes ~15 mm.
//! - Encabezado con logo, título "FORMATO DE ORDEN DE TRABAJO DE MANTENIMIENTO",
//!   página, versión, código y folio.
//! - Secciones: 1 DATOS GENERALES, 2 TIEMPOS Y EXPEDICIÓN, 3 DESCRIPCIÓN DEL
//!   TRABAJO PREVENTIVO, 4 MATERIALES Y REFACCIONES, 5 OBSERVACIONES Y
//!   DIAGNÓSTICO, firmas y pie "Sistema de Gestión de Mantenimiento Preventivo".
//! - Las actividades seleccionadas se numeran y se marcan con casillas.
//!
//! TODO(fase 4):
//! - Definir `PlantillaOt` con los datos de cabecera configurables (versión,
//!   código de formato, nombres de quien autoriza) para no hardcodearlos.
//! - Implementar `generar(&OrdenTrabajo, &Maquina, &Supervisor, &Tecnico,
//!   &ConfiguracionPdf) -> Result<Vec<u8>, ErrorPdf>`; devolver bytes para poder
//!   probar sin escribir archivo.
//! - Implementar `guardar(bytes, ruta) -> Result<(), ErrorPdf>` con creación de
//!   directorios y escritura atómica (temporal + rename).
//! - Cargar el logo desde `assets/imagenes/logo.png` con `RawImage`; si falta,
//!   generar el PDF sin logo y registrar un warning (no fallar).
//! - Usar una fuente con soporte de acentos (o las fuentes incorporadas de
//!   printpdf comprobando que los textos españoles se ven bien).
//! - Partir el texto largo en varias líneas; no dibujar una sola línea que se
//!   salga de la página.
//! - Probar que el PDF generado empieza con `%PDF-` y tiene tamaño > 1 KB.
//!
//! Consultar la API exacta de printpdf 0.13 en <https://docs.rs/printpdf/0.13.1>.
//! No copiar el código de FPDF del notebook: la API es distinta.
