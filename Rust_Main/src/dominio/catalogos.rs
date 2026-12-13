//! Catálogos estáticos heredados del notebook.
//!
//! Aquí viven los datos que no cambian con frecuencia y que la GUI usa para
//! poblar listas. No son tablas de la base de datos en la primera versión.
//!
//! Contenido a portar (copiar el texto exacto desde el notebook):
//!
//! - Celdas 46: `areas_tecnicos`, relación puesto/área -> máquinas sugeridas.
//! - Celda 47: `procedimientos_inspeccion`, 10 listas numeradas por tipo de
//!   máquina (Caldera, Compresor de tornillo de aire, Compresor de tornillo de
//!   refrigeración, Bandas Transportadoras, Subestaciones, CCM, Compresores de
//!   Pistón, Elevador de Cangilones, Gusanos Helicoidales, Torre de Enfriamiento).
//! - Celda 48: `personal_realiza` (equipos internos y empresas externas).
//! - Celda 53: departamentos solicitantes y tipos de mantenimiento.
//! - Celda 55: semilla de 9 máquinas.
//!
//! TODO(fase 3):
//! - Definir constantes `&[&str]` o `phf`/`LazyLock` para cada catálogo.
//! - Implementar `procedimientos_para(nombre_maquina: &str) -> &'static [&'static str]`
//!   normalizando mayúsculas, acentos y espacios.
//! - Implementar `equipo_interno_para(puesto: Puesto) -> &'static str`.
//! - Añadir pruebas que verifiquen que los 10 tipos de máquina tienen lista y
//!   que ninguna lista está vacía.
//! - Mantener los textos en español; son el contenido de la OT y del PDF.
//!
//! Nota: el notebook usa `"Intrumentación"` con un typo. La versión Rust debe
//! usar `"Instrumentación"` y ofrecer una función de normalización para datos
//! históricos.
