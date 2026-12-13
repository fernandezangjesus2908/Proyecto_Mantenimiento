//! Importación y exportación CSV.
//!
//! El notebook usaba CSV como almacén principal antes de SQLite
//! (`maquinas.csv`, `historial_ots.csv`) y también generaba reportes. Este
//! módulo sirve para:
//! - Migrar datos históricos una sola vez.
//! - Exportar reportes para Excel.
//!
//! TODO(fase 7):
//! - Implementar `importar_maquinas(conn, ruta) -> Result<ResumenImportacion, ...>`
//!   con `csv::ReaderBuilder` y cabeceras explícitas.
//! - Implementar `importar_historial_ots(conn, ruta)` tolerando los tres formatos
//!   de folio del notebook; registrar filas rechazadas con número de línea.
//! - Implementar `exportar_ots(conn, ruta, filtro)` con `csv::Writer` y
//!   codificación UTF-8.
//! - Usar `serde` para las filas o leer campo a campo; no asumir orden de
//!   columnas.
//! - No sobrescribir archivos existentes sin confirmación.
//! - Probar ida y vuelta: exportar, reimportar en base limpia, comparar conteos.
