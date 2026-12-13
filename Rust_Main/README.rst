==========================================================
Rust_Main · Sistema GMAO de mantenimiento preventivo
==========================================================

Estado: **esqueleto de estructura**. Este crate compila, pero todavía no
contiene la lógica del sistema. El código lo implementa el equipo siguiendo la
guía.

La guía completa, con el orden de implementación, el modelo de datos, las
decisiones de diseño y las firmas sugeridas, está en::

    docs/GUIA_IMPLEMENTACION_RUST.rst

El proyecto nace del notebook ``Programa_de_mantenimiento_v2.ipynb`` y conserva
su alcance funcional: órdenes de trabajo (OT), PDF, base SQLite, exportación CSV,
correo y una interfaz de escritorio.

Inicio rápido
=============

.. code-block:: bash

   cd Rust_Main
   cp .env.example .env      # rellenar credenciales locales
   cargo check
   cargo test
   cargo run

Antes de programar, abre el proyecto en VS Code y comprueba que rust-analyzer
muestra tipos y autocompletado (ver la guía, sección "Abrir el proyecto").

Autocompletado
==============

El autocompletado lo da la extensión ``rust-lang.rust-analyzer`` y solo
funciona dentro de código Rust. Los archivos de este esqueleto son casi todos
comentarios ``//!`` y ``//``; dentro de un comentario es normal que no aparezcan
tipos ni métodos de Rust. Para comprobarlo:

1. Abre ``Proyectos.code-workspace`` (o la carpeta ``Rust_Main``).
2. Espera a que la barra de estado indique que rust-analyzer terminó de indexar.
3. Abre ``src/dominio/maquina.rs`` y, en una línea nueva **fuera** del bloque de
   comentarios, escribe ``fn prueba() { let v = Vec::``.
4. Deben aparecer sugerencias como ``new`` o ``with_capacity``. Bórralas al
   terminar.

Si no aparece nada, pulsa ``Ctrl+Espacio``, comprueba que el idioma del archivo
es **Rust** (esquina inferior derecha) y ejecuta en la paleta de comandos
**Rust Analyzer: Restart Server**. La configuración del workspace ya incluye
``linkedProjects``, ``files.associations`` y sugerencias activadas también en
comentarios.

Estructura
==========

.. code-block:: text

   Rust_Main/
   ├── src/
   │   ├── dominio/         Entidades y reglas puras
   │   ├── persistencia/    SQLite, migraciones y repositorios
   │   ├── servicios/       Casos de uso: folios, PDF, correo, CSV
   │   ├── interfaz/        GUI con egui/eframe
   │   └── utilidades/      Fechas, errores y logging
   ├── migrations/          Esquema SQL versionado
   ├── assets/              Logo y plantillas
   ├── datos/               Base de datos y PDFs generados (ignorados por git)
   ├── tests/               Pruebas de integración
   └── docs/                Guía de implementación

Seguridad
=========

- No copies al repositorio las credenciales que aparecen en el notebook.
  Revoca la contraseña de aplicación expuesta y genera una nueva.
- Las credenciales van en ``.env`` (ignorado por git).
- La carpeta ``datos/`` puede contener datos personales; no se versiona.

Bitácora
========

Cualquier agente o persona que modifique el proyecto debe registrar el trabajo en
``../docs/BITACORA_IA.md``, según ``../AGENTS.md``.
