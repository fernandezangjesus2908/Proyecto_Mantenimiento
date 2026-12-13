//! Pantalla "Historial de órdenes de trabajo".
//!
//! TODO(fase 6):
//! - Mostrar tabla con folio, máquina, tipo, fecha, estado y correo enviado.
//! - Filtros: máquina, estado y rango de fechas.
//! - Botones: abrir PDF, reintentar correo, cerrar OT, exportar CSV.
//! - Confirmar acciones destructivas o irreversibles.
//! - No cargar todos los PDFs en memoria; abrir con el visor del sistema
//!   (`open`/`xdg-open` según plataforma, o `rfd` para elegir).
//! - Paginar o limitar a las últimas N OT para que la UI siga fluida.
