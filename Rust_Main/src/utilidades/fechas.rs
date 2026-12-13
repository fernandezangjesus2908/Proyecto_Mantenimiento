//! Fechas, horas y zona horaria.
//!
//! El notebook usa `America/Mazatlan`. La zona debe ser configurable
//! (`APP_ZONA_HORARIA`) pero validada con `chrono_tz::Tz`.
//!
//! TODO(fase 1):
//! - Implementar `ahora(zona: Tz) -> DateTime<Tz>`.
//! - Implementar `fecha_local(zona) -> NaiveDate` y `hora_local(zona) -> NaiveTime`.
//! - Implementar `formatear_dd_mm_aaaa(fecha) -> String` (formato de la OT).
//! - Implementar `formatear_iso(fecha_hora) -> String` con offset, para guardar
//!   en SQLite y poder ordenar como texto.
//! - Implementar `parsear_fecha(texto) -> Result<NaiveDate, ErrorFecha>` tolerando
//!   `dd/mm/aaaa` y `aaaa-mm-dd` (datos históricos).
//! - Probar el cambio de día y el horario de verano con fechas conocidas.
//! - No usar `Local::now()` directamente: depende de la configuración del
//!   sistema y haría las pruebas no deterministas.
