//! Pruebas de integración del esqueleto.
//!
//! Estas pruebas se ejecutan con `cargo test`. A medida que se implementen las
//! fases de la guía, añadir aquí los flujos completos (base en memoria, PDF en
//! un directorio temporal y correo simulado).
//!
//! No se envían correos reales ni se toca la base de datos de `datos/`.

use std::path::Path;

#[test]
fn la_guia_de_implementacion_esta_presente() {
    let guia = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs")
        .join("GUIA_IMPLEMENTACION_RUST.md");

    assert!(
        guia.is_file(),
        "falta la guía de implementación en {}",
        guia.display()
    );

    let contenido = std::fs::read_to_string(&guia).expect("la guía debe ser UTF-8");
    assert!(
        contenido.contains("Fase 1"),
        "la guía debe describir las fases de implementación"
    );
}

#[test]
fn el_esqueleto_compila_y_expone_los_modulos() {
    // Si este test compila, el árbol de módulos de `src/lib.rs` es válido.
    // Cuando existan tipos, sustituir por aserciones reales sobre el dominio.
    let _ = mantenimiento::dominio::maquina::descripcion_de_la_capa();
}
