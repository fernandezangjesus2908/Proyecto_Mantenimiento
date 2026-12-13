=====================================================================
Guía de implementación · Rust_Main · Sistema GMAO de mantenimiento
=====================================================================

:Versión del esqueleto: 0.1.0
:Fecha: 2026-12-07
:Origen funcional: ``Programa_de_mantenimiento_v2.ipynb``
:Público: equipo que implementará el código en Rust
:Estado: estructura creada, lógica pendiente

Esta guía explica qué hay en el esqueleto, qué falta, en qué orden
implementarlo y cómo comprobar cada paso. El código lo escribe el equipo: aquí
solo se dan responsabilidades, firmas sugeridas, decisiones de diseño, DDL de
referencia y criterios de aceptación.

.. contents::
   :depth: 2
   :local:

1. Objetivo y alcance
=====================

El objetivo es reemplazar el notebook por una aplicación de escritorio en Rust
que permita:

- Registrar máquinas, componentes, técnicos, supervisores, tareas, planes de
  mantenimiento y almacén.
- Crear órdenes de trabajo (OT) con folio único, actividades sugeridas,
  observaciones y datos de firmas.
- Generar la OT en PDF con el formato institucional.
- Guardar las OT en SQLite y exportarlas a CSV.
- Enviar la OT por correo al responsable, con el PDF adjunto.
- Consultar el historial y dar seguimiento al estado de cada OT.

Queda fuera de la primera versión:

- Aplicación web o multiusuario con servidor.
- Autenticación y roles.
- Firma electrónica.
- Cálculo automático de vencimientos y generación masiva de OT (se puede añadir
  después; el modelo de datos ya lo permite).
- Descuento automático de almacén al cerrar una OT (decidir antes de
  implementarlo; ver sección 9).

2. Estado del esqueleto
=======================

Ya está hecho:

- Crate ``Rust_Main`` con biblioteca (``mantenimiento``) y ejecutable
  (``mantenimiento``).
- Árbol de módulos en español, con un archivo por responsabilidad.
- Dependencias fijadas en ``Cargo.toml`` (versiones verificadas en crates.io en
  diciembre de 2026).
- Configuración de rust-analyzer para autocompletado en todo el proyecto.
- Migraciones vacías preparadas para el DDL.
- Carpetas de assets, datos y pruebas.
- Esta guía y la bitácora de agentes.

No está hecho:

- Ninguna entidad, repositorio, servicio ni pantalla tiene lógica.
- Las migraciones no crean tablas todavía.
- ``cargo run`` solo imprime un mensaje.

Regla de trabajo: los archivos contienen comentarios ``TODO(fase N)``. Al
implementar, borra el ``TODO`` correspondiente y deja el código y las pruebas.
No agregues un archivo ``.rs`` sin declararlo en el ``mod.rs`` de su carpeta (o
en ``src/lib.rs``), porque rust-analyzer no lo analizará.

3. Requisitos del entorno
=========================

Software mínimo
---------------

- Rust estable mediante ``rustup``. El proyecto usa edición 2024; con Rust
  1.88 o superior es suficiente (printpdf 0.13 lo exige). En el equipo de
  referencia hay 1.100.0.
- ``rustfmt``, ``clippy`` y ``rust-analyzer`` como componentes de rustup.
- Visual Studio Code con la extensión **rust-analyzer** (``rust-lang.rust-analyzer``).
- En Linux, bibliotecas de desarrollo para la ventana y TLS:

No se incluye un ``rust-toolchain.toml`` a propósito: un archivo con
``channel = "stable"`` puede hacer que rustup intente actualizar el toolchain
completo al abrir el proyecto. Usa el toolchain estable que ya tengas instalado y
fija la versión solo si el equipo lo necesita.

.. code-block:: bash

   sudo apt install build-essential pkg-config libssl-dev \
       libx11-dev libxkbcommon-dev libwayland-dev libgtk-3-dev

``rusqlite`` usa la feature ``bundled``: compila SQLite y no necesita
``libsqlite3-dev``. ``lettre`` usa ``rustls``: no necesita OpenSSL en tiempo de
ejecución, aunque ``libssl-dev`` no estorba.

Comprobación
------------

.. code-block:: bash

   rustc --version
   cargo --version
   rustup component list --installed
   rust-analyzer --version

Deben aparecer ``rustfmt-x86_64-...``, ``clippy-x86_64-...`` y
``rust-analyzer-x86_64-...``. Si falta alguno:

.. code-block:: bash

   rustup component add rustfmt clippy rust-analyzer

4. Abrir el proyecto y activar el autocompletado
================================================

El autocompletado lo proporciona rust-analyzer, no una extensión mágica. Para
que funcione, el servidor debe conocer el ``Cargo.toml`` y el árbol de módulos.

Opción A: abrir el workspace completo
-------------------------------------

Abre ``Proyectos/Proyectos.code-workspace``. Ya incluye
``./Proyecto_Mantenimiento/Rust_Main/Cargo.toml`` en
``rust-analyzer.linkedProjects``. Espera a que termine la indexación (barra de
estado: "rust-analyzer: Indexing...").

Opción B: abrir solo ``Rust_Main``
----------------------------------

Abre la carpeta ``Rust_Main`` en VS Code. El archivo
``Rust_Main/.vscode/settings.json`` declara ``./Cargo.toml`` como proyecto y
activa las opciones de análisis.

Qué se configuró
----------------

- ``rust-analyzer.linkedProjects``: incluye el crate dentro del workspace
  multi-raíz. Solo los crates de esa lista reciben autocompletado.
- ``files.associations``: fuerza que todo ``*.rs`` se abra como Rust, aunque
  otra extensión haya cambiado la asociación.
- ``rust-analyzer.check.command = "clippy"``: los errores se revisan con Clippy
  al guardar.
- ``rust-analyzer.cargo.allFeatures = true``: analiza todas las features.
- ``rust-analyzer.inlayHints``: muestra tipos inferidos y nombres de parámetros.
- ``editor.quickSuggestions`` para Rust, incluidos comentarios y cadenas.
- ``rust-analyzer.restartServerOnConfigChange``: al cambiar esta configuración,
  el servidor se reinicia solo.
- ``editor.formatOnSave`` para Rust con ``rustfmt``.
- ``files.watcherExclude`` para ``target/``: evita que la indexación se dispare
  con archivos de compilación.
- ``[restructuredtext]``: sugerencias activadas para editar esta guía.

Cómo verificar que hay autocompletado
-------------------------------------

1. Abre ``src/dominio/maquina.rs``.
2. Dentro de un comentario no habrá sugerencias de Rust (es normal). Crea una
   función temporal: escribe ``fn prueba() { let v = Vec::`` y comprueba que
   aparecen métodos como ``new``, ``with_capacity``, etc.
3. Pasa el cursor sobre ``Vec``: debe mostrar la ruta ``std::vec::Vec``.
4. Escribe ``crate::``: deben aparecer ``configuracion``, ``dominio``,
   ``persistencia``, ``servicios``, ``interfaz`` y ``utilidades``.
5. Borra la función temporal.

Si no hay autocompletado
------------------------

- Revisa **Ver > Resultados** y el canal **Rust Analyzer**. El error más común
  es "failed to load workspace" o un ``Cargo.toml`` mal formado.
- Ejecuta ``cargo metadata --no-deps`` en ``Rust_Main``. Si falla, el problema
  es del manifiesto, no de la extensión.
- Paleta de comandos: **Rust Analyzer: Restart Server**. Si acabas de cambiar
  ``linkedProjects``, también **Developer: Reload Window**.
- Comprueba que la extensión instalada es ``rust-lang.rust-analyzer`` (no la
  antigua ``rust-lang.rust``).
- Comprueba la esquina inferior derecha del editor: debe decir **Rust**, no
  **Plain Text**. Si dice otra cosa, usa **Change Language Mode > Rust**.
- Si el cursor está dentro de un comentario, prueba en una línea nueva de
  código o pulsa ``Ctrl+Espacio``. rust-analyzer no sugiere métodos dentro de
  ``//`` o ``//!``.
- Si abriste una subcarpeta, verifica que ``rust-analyzer.linkedProjects``
  apunte a ``./Cargo.toml`` y no a una ruta absoluta de otra máquina.
- Si el archivo pertenece a otro crate del workspace (por ejemplo
  ``PlatformCraft`` o ``SysDynamincsCraft``), añade su ``Cargo.toml`` a
  ``linkedProjects`` y reinicia el servidor. No se enlazan todos por defecto
  para no indexar crates ajenos a este proyecto.
- Si el proyecto está en una ruta con espacios (como este equipo), no pasa nada;
  rust-analyzer la soporta. No muevas el proyecto a otra ruta para "arreglarlo".
- Espera: la primera indexación de ``eframe`` y ``printpdf`` puede tardar varios
  minutos.

Regla de oro de los módulos
---------------------------

Cada archivo ``.rs`` debe estar declarado:

- ``src/lib.rs`` declara ``configuracion``, ``dominio``, ``persistencia``,
  ``servicios``, ``interfaz`` y ``utilidades``.
- Cada ``mod.rs`` declara sus archivos hijos.
- ``src/main.rs`` es el binario y usa la biblioteca mediante
  ``mantenimiento::...``.

Si creas ``src/servicios/nuevo.rs``, añade ``pub mod nuevo;`` en
``src/servicios/mod.rs``. Si no, el archivo se ignora.

5. Estructura del proyecto
==========================

.. code-block:: text

   Rust_Main/
   ├── Cargo.toml
   ├── Cargo.lock                  (se genera; se versiona en una app)
   ├── .env.example
   ├── .gitignore
   ├── README.rst
   ├── .vscode/
   │   ├── settings.json           (autocompletado local)
   │   └── extensions.json
   ├── src/
   │   ├── lib.rs                  Mapa de módulos
   │   ├── main.rs                 Arranque del binario
   │   ├── configuracion.rs        Variables de entorno
   │   ├── dominio/
   │   │   ├── mod.rs
   │   │   ├── maquina.rs
   │   │   ├── componente.rs
   │   │   ├── tarea.rs
   │   │   ├── plan_mantenimiento.rs
   │   │   ├── orden_trabajo.rs
   │   │   ├── personal.rs
   │   │   ├── almacen.rs
   │   │   └── catalogos.rs
   │   ├── persistencia/
   │   │   ├── mod.rs
   │   │   ├── conexion.rs
   │   │   ├── migraciones.rs
   │   │   ├── repositorio_maquinas.rs
   │   │   ├── repositorio_personal.rs
   │   │   ├── repositorio_planes.rs
   │   │   ├── repositorio_almacen.rs
   │   │   └── repositorio_ots.rs
   │   ├── servicios/
   │   │   ├── mod.rs
   │   │   ├── folios.rs
   │   │   ├── generador_pdf.rs
   │   │   ├── correo.rs
   │   │   ├── ordenes_trabajo.rs
   │   │   └── exportacion_csv.rs
   │   ├── interfaz/
   │   │   ├── mod.rs
   │   │   ├── app.rs
   │   │   └── pantallas/
   │   │       ├── mod.rs
   │   │       ├── nueva_ot.rs
   │   │       ├── historial.rs
   │   │       └── catalogos.rs
   │   └── utilidades/
   │       ├── mod.rs
   │       ├── errores.rs
   │       ├── fechas.rs
   │       └── logging.rs
   ├── migrations/
   │   ├── 0001_esquema_inicial.sql
   │   └── 0002_datos_semilla.sql
   ├── assets/
   │   ├── imagenes/               (logo.png)
   │   └── plantillas/
   ├── datos/                      (DB y PDFs; ignorado por git)
   ├── tests/
   │   └── integracion.rs
   └── docs/
       └── GUIA_IMPLEMENTACION_RUST.rst

La bitácora de agentes no vive dentro del crate: está en
``../docs/BITACORA_IA.md``, junto a ``AGENTS.md``, en la raíz de
``Proyecto_Mantenimiento``.

6. Arquitectura y flujo
=======================

Dirección de dependencias
-------------------------

.. code-block:: text

   interfaz  ->  servicios  ->  persistencia  ->  dominio
        \            \              /
         \            utilidades   /
          \______________________/

- ``dominio`` no importa ninguna otra capa.
- ``persistencia`` importa ``dominio``.
- ``servicios`` importa ``dominio`` y ``persistencia``.
- ``interfaz`` importa ``servicios`` y ``dominio``; nunca SQL.
- ``utilidades`` no importa las demás capas.

Flujo de una OT nueva
---------------------

1. La persona elige máquina, tipo, departamento, supervisor, técnico y
   actividades en la pantalla "Nueva OT".
2. La interfaz valida lo básico y llama a
   ``servicios::ordenes_trabajo::crear_ot``.
3. El servicio valida de nuevo (nunca confiar solo en la UI).
4. Abre una transacción SQLite.
5. Calcula la fecha local y pide ``siguiente_folio`` a
   ``repositorio_ots``; la secuencia se incrementa en la misma transacción.
6. Inserta la OT y sus actividades.
7. Genera el PDF en memoria con ``generador_pdf``.
8. Guarda el PDF en ``datos/ordenes_trabajo/OT_<folio>.pdf`` y actualiza
   ``ruta_pdf``.
9. Confirma la transacción.
10. Envía el correo fuera de la transacción. Si falla, la OT ya está guardada con
    ``correo_enviado = 0`` y la pantalla de historial permite reintentar.

Si falla el PDF, se revierte la transacción: no debe quedar una OT en la base
sin su documento. Si falla el correo, no se revierte la OT: el documento ya
existe y el envío es reintentable.

Estados de la OT
----------------

.. code-block:: text

   Abierta --cerrar--> Cerrada
      |                   ^
      |                   |
      +--> EnProceso -----+
      |
      +--> Cancelada

Reglas sugeridas:

- ``Abierta`` se asigna al crear.
- ``EnProceso`` se usa cuando el técnico empieza el trabajo.
- ``Cerrada`` exige fecha de ejecución y horas reales.
- ``Cancelada`` exige motivo en observaciones.
- Una OT cerrada no se reabre sin una entrada nueva en la bitácora y una
  decisión documentada.

Concurrencia en la GUI
----------------------

La generación de PDF y el envío de correo pueden tardar. No bloquees el hilo de
la interfaz:

- Usa ``std::thread`` y ``std::sync::mpsc`` (sin dependencias extra).
- Pasa al hilo solo datos ``Send`` (por ejemplo, ``NuevaOt`` y la configuración
  SMTP). ``rusqlite::Connection`` no es ``Sync``; abre una conexión nueva dentro
  del hilo o haz el trabajo de base en el hilo principal y deja el correo en
  segundo plano.
- Mientras se ejecuta, muestra un spinner y deshabilita el botón.
- Procesa los mensajes en ``update`` con ``try_recv``.

7. Modelo de datos
==================

Decisiones respecto del notebook
--------------------------------

.. list-table::
   :header-rows: 1
   :widths: 30 70

   * - Tema
     - Decisión
   * - Tabla de OT
     - Usar una sola tabla ``ordenes_trabajo``. El notebook mezclaba
       ``historial_ots`` y ``ordenes_trabajo`` (celdas 21 y 39). El historial es
       una consulta, no otra tabla.
   * - Folio
     - ``TEXT`` con formato ``OT-<CODIGO>-<AAAAMMDD>-<NNN>`` y ``UNIQUE``. No
       usar un entero autoincremental: el folio visible debe ser estable y
       legible.
   * - Frecuencia
     - ``frecuencia_dias INTEGER`` con ``CHECK > 0``. El texto ``"Dias"`` del
       notebook no aporta información.
   * - Horas
     - ``REAL``, no ``INTEGER``: el notebook ya mostraba horas estimadas y
       reales que pueden ser decimales.
   * - Relaciones
     - Claves foráneas por ``id`` con ``ON DELETE`` explícito. El notebook
       relacionaba por texto (``codigo_maquina``), lo que permite huérfanos.
   * - Fechas
     - Texto ISO 8601 con offset (``2026-12-07T08:30:00-07:00``). Se ordena
       como texto y conserva la zona.
   * - Estado
     - ``TEXT`` con ``CHECK``; los valores válidos están en un solo lugar
       (constantes y enum de dominio).
   * - Borrado
     - Baja lógica (``activo = 0``) en catálogos. No borrar máquinas con OT.

DDL recomendado
---------------

Pega este bloque en ``migrations/0001_esquema_inicial.sql`` y ajústalo si el
equipo toma otra decisión. Está pensado para SQLite 3.35 o superior (incluida
por ``rusqlite`` con ``bundled``).

.. code-block:: sql

   CREATE TABLE maquinas (
       id_maquina   INTEGER PRIMARY KEY AUTOINCREMENT,
       codigo       TEXT    NOT NULL UNIQUE,
       nombre       TEXT    NOT NULL,
       ubicacion    TEXT    NOT NULL DEFAULT '',
       activo       INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0, 1))
   );

   CREATE TABLE componentes (
       id_componente  INTEGER PRIMARY KEY AUTOINCREMENT,
       id_maquina     INTEGER NOT NULL
                      REFERENCES maquinas(id_maquina) ON DELETE CASCADE,
       nombre_sistema TEXT,
       nombre_pieza   TEXT NOT NULL
   );
   CREATE INDEX idx_componentes_maquina ON componentes(id_maquina);

   CREATE TABLE catalogo_tareas (
       id_tarea    INTEGER PRIMARY KEY AUTOINCREMENT,
       nombre      TEXT NOT NULL UNIQUE,
       descripcion TEXT,
       tipo        TEXT
   );

   CREATE TABLE plan_mantenimiento (
       id_plan         INTEGER PRIMARY KEY AUTOINCREMENT,
       id_maquina      INTEGER NOT NULL
                       REFERENCES maquinas(id_maquina) ON DELETE CASCADE,
       id_tarea        INTEGER NOT NULL
                       REFERENCES catalogo_tareas(id_tarea),
       frecuencia_dias INTEGER NOT NULL CHECK (frecuencia_dias > 0),
       activo          INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0, 1)),
       UNIQUE (id_maquina, id_tarea)
   );

   CREATE TABLE tecnicos (
       id_tecnico INTEGER PRIMARY KEY AUTOINCREMENT,
       nombre     TEXT NOT NULL,
       apellidos  TEXT NOT NULL DEFAULT '',
       puesto     TEXT NOT NULL,
       correo     TEXT,
       activo     INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0, 1))
   );

   CREATE TABLE supervisores (
       id_supervisor INTEGER PRIMARY KEY AUTOINCREMENT,
       nombre        TEXT NOT NULL,
       apellidos     TEXT NOT NULL DEFAULT '',
       departamento  TEXT NOT NULL,
       correo        TEXT,
       activo        INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0, 1))
   );

   CREATE TABLE almacen_general (
       id_articulo   INTEGER PRIMARY KEY AUTOINCREMENT,
       codigo        TEXT UNIQUE,
       descripcion   TEXT NOT NULL,
       tipo          TEXT NOT NULL CHECK (tipo IN ('Refacción', 'Insumo')),
       unidad_medida TEXT NOT NULL CHECK (unidad_medida IN ('PZA', 'L', 'KG', 'BOTE')),
       stock_actual  REAL NOT NULL DEFAULT 0 CHECK (stock_actual >= 0),
       stock_minimo  REAL NOT NULL DEFAULT 0 CHECK (stock_minimo >= 0)
   );

   CREATE TABLE ordenes_trabajo (
       folio                    TEXT PRIMARY KEY,
       id_maquina               INTEGER NOT NULL REFERENCES maquinas(id_maquina),
       tipo_mantenimiento       TEXT NOT NULL
                                CHECK (tipo_mantenimiento IN ('Preventivo', 'Correctivo', 'Predictivo')),
       departamento_solicitante TEXT NOT NULL,
       id_supervisor            INTEGER REFERENCES supervisores(id_supervisor),
       id_tecnico_recibio       INTEGER REFERENCES tecnicos(id_tecnico),
       realizado_por_tipo       TEXT NOT NULL
                                CHECK (realizado_por_tipo IN ('Interno', 'Externo')),
       realizado_por            TEXT NOT NULL,
       descripcion_trabajo      TEXT NOT NULL,
       observaciones            TEXT,
       materiales               TEXT,
       horas_hombre_estimadas   REAL CHECK (horas_hombre_estimadas IS NULL OR horas_hombre_estimadas >= 0),
       horas_hombre_reales      REAL CHECK (horas_hombre_reales IS NULL OR horas_hombre_reales >= 0),
       fecha_creacion           TEXT NOT NULL,
       fecha_ejecucion          TEXT,
       estado                   TEXT NOT NULL DEFAULT 'Abierta'
                                CHECK (estado IN ('Abierta', 'EnProceso', 'Cerrada', 'Cancelada')),
       ruta_pdf                 TEXT,
       correo_enviado           INTEGER NOT NULL DEFAULT 0 CHECK (correo_enviado IN (0, 1))
   );
   CREATE INDEX idx_ot_maquina_fecha ON ordenes_trabajo(id_maquina, fecha_creacion);
   CREATE INDEX idx_ot_estado        ON ordenes_trabajo(estado);

   CREATE TABLE actividades_ot (
       id_actividad INTEGER PRIMARY KEY AUTOINCREMENT,
       folio        TEXT NOT NULL
                    REFERENCES ordenes_trabajo(folio) ON DELETE CASCADE,
       orden        INTEGER NOT NULL CHECK (orden > 0),
       descripcion  TEXT NOT NULL,
       completada   INTEGER NOT NULL DEFAULT 0 CHECK (completada IN (0, 1)),
       UNIQUE (folio, orden)
   );
   CREATE INDEX idx_actividades_folio ON actividades_ot(folio);

   CREATE TABLE secuencias_folio (
       codigo_maquina TEXT NOT NULL,
       fecha          TEXT NOT NULL,          -- YYYY-MM-DD local
       ultimo         INTEGER NOT NULL DEFAULT 0,
       PRIMARY KEY (codigo_maquina, fecha)
   );

Notas:

- ``PRAGMA foreign_keys = ON`` se ejecuta en ``conexion.rs`` al abrir; SQLite lo
  olvida en cada conexión.
- No uses ``AUTOINCREMENT`` en ``ordenes_trabajo``: el folio es la clave.
- ``ubicacion`` conserva el nombre del notebook. Si el equipo distingue entre
  área (Eléctrica, Producción, Servicio) y ubicación física, añade una columna
  ``area`` en una migración nueva; no reutilices ``ubicacion`` para dos cosas.
- Para almacenar el detalle de materiales de la OT se puede usar ``materiales``
  como texto en la primera versión. Si se necesita inventario por OT, crear
  ``materiales_ot`` en una migración posterior.

Migraciones
-----------

``migraciones.rs`` aplica los archivos en orden y usa ``PRAGMA user_version``.

.. code-block:: rust

   const MIGRACIONES: &[(u32, &str)] = &[
       (1, include_str!("../../migrations/0001_esquema_inicial.sql")),
       (2, include_str!("../../migrations/0002_datos_semilla.sql")),
   ];

   pub fn aplicar(conn: &mut rusqlite::Connection) -> Result<(), ErrorPersistencia>;

Reglas:

- Cada migración va en una transacción. Si falla, no se actualiza
  ``user_version``.
- No edites una migración ya aplicada en una base real; crea ``0003_...``.
- ``include_str!`` incrusta el SQL en el binario: el ejecutable no necesita la
  carpeta ``migrations`` al distribuirse.
- En desarrollo puedes borrar ``datos/mantenimiento_preventivo.db`` para volver
  a empezar; en producción, haz copia antes.

Datos semilla
-------------

Máquinas del notebook (celda 55), con ``ubicacion`` tal como la usó el
notebook:

.. code-block:: sql

   INSERT OR IGNORE INTO maquinas (codigo, nombre, ubicacion) VALUES
       ('ELE-01', 'Subestaciones', 'Eléctrica'),
       ('ELE-02', 'Centro de Control de Motores', 'Eléctrica'),
       ('PRO-01', 'Gusanos Helicoidales', 'Producción'),
       ('PRO-02', 'Elevador de Cangilones', 'Producción'),
       ('PRO-03', 'Bandas Transportadoras', 'Producción'),
       ('SER-01', 'Caldera', 'Servicio'),
       ('SER-02', 'Compresor de tornillo de aire', 'Servicio'),
       ('SER-03', 'Compresor de tornillo de refrigeración', 'Servicio'),
       ('SER-04', 'Compresores de Pistón', 'Servicio');

Añade tareas y planes de ejemplo, pero **no** datos personales reales. Para
técnicos y supervisores usa nombres ficticios y correos ``example.com``.

Migración de datos históricos
-----------------------------

El notebook guardaba ``maquinas.csv`` e ``historial_ots.csv``. Para importarlos:

1. Importa primero las máquinas y verifica que los códigos coinciden.
2. Normaliza los folios históricos. Si no cumplen el formato nuevo, consérvalos
   como están (son historia) y genera folios nuevos solo para OT nuevas.
3. Registra en un CSV aparte las filas rechazadas, con número de línea y motivo.
4. No importes correos ni nombres si no hay autorización; la base queda fuera de
   git, pero el PDF y los logs también contienen datos personales.

8. Catálogos heredados
======================

Áreas y máquinas sugeridas (celda 46)
-------------------------------------

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Puesto / área
     - Máquinas sugeridas
   * - Mecánico
     - Compresor de tornillo de aire, Gusanos Helicoidales, Elevador de
       Cangilones, Bandas Transportadoras
   * - Eléctrico
     - Subestaciones, CCM centro de control de motores, Compresores de Pistón
   * - Instrumentista
     - Caldera, Torre de Enfriamiento, Compresor de tornillo de aire
   * - Refrigeración
     - Compresor de tornillo de refrigeración, Torre de Enfriamiento

Procedimientos de inspección (celda 47)
---------------------------------------

Hay 10 listas numeradas; copia el texto exacto desde el notebook:

- Caldera (6 actividades).
- Compresor de tornillo de aire (5).
- Compresor de tornillo de refrigeración (6).
- Bandas Transportadoras (5).
- Subestaciones (5).
- CCM centro de control de motores (6).
- Compresores de Pistón (6).
- Elevador de Cangilones (6).
- Gusanos Helicoidales (6).
- Torre de Enfriamiento (6).

La función ``procedimientos_para(nombre_maquina)`` debe normalizar mayúsculas,
acentos y espacios, porque el nombre viene de la base y puede variar.

Personal que realiza el trabajo (celda 48)
------------------------------------------

- Interno: Taller Mecánico Interno, Equipo Eléctrico Interno, Instrumentación
  Interna, Refrigeración Interna.
- Externo: Servicios Industriales S.A., Mantenimiento Integral S.A. de C.V.,
  Grupo Técnico Especializado, Corporativo de Servicios, Refacciones y Servicios
  del Norte.

Departamentos y tipos (celda 53)
--------------------------------

- Departamentos solicitantes: Producción, Mantenimiento, Calidad, Ingeniería,
  Seguridad, Operaciones.
- Tipos de mantenimiento: Preventivo, Correctivo, Predictivo.
- Realizado por: Interno, Externo.

Normalización de puestos
------------------------

El notebook escribe ``"Intrumentación"`` (sin la primera ``s``). La versión Rust
debe usar ``"Instrumentación"``. Al leer datos históricos, acepta ambas formas y
convierte a la canónica. Documenta esta decisión en la bitácora.

9. Decisiones de diseño
=======================

Folio
-----

Formato: ``OT-<CODIGO>-<AAAAMMDD>-<NNN>``.

- Ejemplo: ``OT-SER-02-20261207-001``.
- ``NNN`` va de 001 a 999 y se reinicia cada día por máquina.
- Se calcula con ``secuencias_folio`` dentro de la misma transacción que inserta
  la OT. No uses ``SELECT MAX(...) + 1`` sin transacción: dos clics rápidos
  pueden producir el mismo folio.
- El código de máquina puede contener guiones (``SER-02``); el parser debe
  separar por la fecha (8 dígitos) y el sufijo, no por el primer guion.
- Si se supera 999 en un día, devuelve un error claro; no cambies el formato en
  silencio.

La tabla canónica
-----------------

Usa ``ordenes_trabajo``. Si necesitas compatibilidad con consultas del notebook,
crea una vista:

.. code-block:: sql

   CREATE VIEW historial_ots AS
   SELECT folio, id_maquina, horas_hombre_estimadas, horas_hombre_reales,
          materiales, fecha_creacion, estado
   FROM ordenes_trabajo;

No mantengas dos tablas sincronizadas a mano.

Zona horaria
------------

- ``APP_ZONA_HORARIA=America/Mazatlan``.
- Usa ``chrono_tz::Tz`` y ``Utc::now().with_timezone(&tz)``.
- No uses ``Local::now()``: depende de la configuración del sistema y hace que
  las pruebas cambien según la máquina.
- Guarda las fechas con offset para que sigan siendo interpretables si el equipo
  cambia de zona.

Correo
------

- ``lettre`` con SMTP y TLS. Gmail: ``smtp.gmail.com:587`` y contraseña de
  aplicación (requiere verificación en dos pasos).
- Credenciales solo en ``.env``. ``.env`` está en ``.gitignore``.
- El remitente debe coincidir con el usuario SMTP en Gmail.
- Si ``APP_CORREO_PRUEBAS`` está definido, redirige todos los mensajes ahí y
  marca el asunto con ``[PRUEBA]``. Así se prueba sin molestar a nadie.
- El envío no se hace en pruebas automatizadas.

PDF
---

- ``printpdf`` 0.13.1. La API no se parece a FPDF: no traduzcas el código del
  notebook línea por línea; consulta ``https://docs.rs/printpdf/0.13.1``.
- En ``Cargo.toml`` se desactivan las features por defecto (``html``) para no
  arrastrar ``azul-layout``, un motor de maquetación muy pesado. La feature
  ``png`` está activa para incrustar el logo. Si más adelante se necesita
  maquetación HTML/CSS, activa ``html`` y asume el coste de compilación.
- Genera primero en memoria (``Vec<u8>``) y guarda después con escritura
  atómica. Así puedes probar el PDF sin ensuciar ``datos/``.
- El logo es opcional: si falta, genera el documento sin logo y registra un
  warning.
- Comprueba que los acentos y la ``ñ`` se ven bien con la fuente elegida.
- No hardcodees los nombres de quienes firman. Ponlos en configuración o en la
  plantilla, y usa datos ficticios en el repositorio.

Interfaz
--------

- ``eframe``/``egui`` 0.38. Es una GUI inmediata, adecuada para formularios y
  tablas. Se usa el backend ``glow`` (OpenGL) en lugar de ``wgpu`` para que la
  compilación sea más ligera.
- Alternativa: Tauri. Se documenta solo como opción; añade Node.js y una capa
  web, y no es necesaria para este alcance.
- La UI no contiene SQL ni lógica de negocio: llama a servicios.
- Los combos se recargan al cambiar catálogos; no guardes copias obsoletas.

Configuración y errores
-----------------------

- ``dotenvy`` carga ``.env``; si no existe, se usan valores por defecto seguros
  para rutas, pero el correo queda deshabilitado con un mensaje claro.
- ``thiserror`` para errores tipados por capa; ``anyhow`` solo en ``main`` y en
  la frontera de la GUI.
- ``tracing`` para logs. Nunca registres contraseñas, tokens ni cuerpos de
  correo completos.

10. Fases de implementación
===========================

Cada fase termina con código que compila, pruebas y una entrada en la
bitácora de agentes (``../docs/BITACORA_IA.md`` desde la raíz del crate).

Fase 0 · Estructura (completada)
--------------------------------

- [x] Crate, módulos, dependencias, configuración de editor, guía y bitácora.
- [x] ``cargo check`` y ``cargo test`` del esqueleto.

Fase 1 · Dominio, configuración y utilidades
--------------------------------------------

Objetivo: tener tipos válidos y un arranque configurado, sin base de datos.

Archivos: ``configuracion.rs``, ``dominio/*.rs``, ``utilidades/*.rs``,
``main.rs``.

Tareas:

- [ ] Definir entidades y enums (sección 5 de cada archivo).
- [ ] Implementar validaciones de dominio con errores tipados.
- [ ] Implementar ``AppConfig::from_env`` y la carga de ``.env``.
- [ ] Implementar fechas con ``chrono-tz``.
- [ ] Inicializar ``tracing``.
- [ ] Pruebas unitarias de validaciones, folio (formato) y fechas.

Criterio: ``cargo test`` pasa sin tocar SQLite ni red.

Fase 2 · Persistencia
---------------------

Objetivo: crear la base, aplicar migraciones y hacer CRUD.

Archivos: ``persistencia/*.rs``, ``migrations/*.sql``.

Tareas:

- [ ] Pegar el DDL y los datos semilla.
- [ ] Implementar ``conexion::abrir`` y ``abrir_en_memoria``.
- [ ] Implementar ``migraciones::aplicar`` con ``user_version``.
- [ ] Implementar repositorios de máquinas, personal, planes y almacén.
- [ ] Implementar ``repositorio_ots`` (incluida la secuencia de folio).
- [ ] Pruebas de integración con base en memoria.

Criterio: una base nueva queda con todas las tablas y los datos semilla; aplicar
migraciones dos veces no duplica nada.

Fase 3 · Servicios de OT y folios
----------------------------------

Objetivo: crear una OT completa en la base (sin PDF ni correo todavía).

Archivos: ``servicios/folios.rs``, ``servicios/ordenes_trabajo.rs``.

Tareas:

- [ ] Implementar ``formatear`` y ``parsear`` de folios.
- [ ] Implementar ``crear_ot`` con transacción.
- [ ] Insertar actividades.
- [ ] Implementar cierre y cambio de estado.
- [ ] Pruebas: folio único, rollback si falla una inserción, OT con actividades.

Criterio: crear 3 OT seguidas del mismo día y máquina produce ``001``, ``002`` y
``003``; al día siguiente vuelve a ``001``.

Fase 4 · PDF
------------

Objetivo: generar el documento con el formato del notebook.

Archivos: ``servicios/generador_pdf.rs``.

Tareas:

- [ ] Crear la plantilla A4 y el encabezado.
- [ ] Dibujar las cinco secciones, actividades, firmas y pie.
- [ ] Cargar el logo opcional.
- [ ] Guardar de forma atómica.
- [ ] Prueba: el PDF empieza con ``%PDF-`` y pesa más de 1 KB.

Criterio: el PDF se abre en un visor, cabe en una página (o pagina
correctamente) y los acentos se ven bien.

Fase 5 · Correo
---------------

Objetivo: enviar la OT con el PDF adjunto.

Archivos: ``servicios/correo.rs``, ``servicios/ordenes_trabajo.rs``.

Tareas:

- [ ] Construir el mensaje (asunto, cuerpo, adjunto).
- [ ] Configurar SMTP con TLS.
- [ ] Implementar el modo de pruebas.
- [ ] Integrar el envío tras confirmar la OT.
- [ ] Prueba sin red: constructor del mensaje y error de configuración.

Criterio: con credenciales válidas y ``APP_CORREO_PRUEBAS``, el correo llega a
la cuenta de prueba con el PDF adjunto.

Fase 6 · Interfaz
-----------------

Objetivo: operar el sistema sin tocar código.

Archivos: ``interfaz/*.rs``.

Tareas:

- [ ] Ventana principal y navegación.
- [ ] Pantalla "Nueva OT" con combos y actividades dinámicas.
- [ ] Validación y mensajes de error.
- [ ] Pantalla "Historial" con filtros y reintento de correo.
- [ ] Pantalla "Catálogos".
- [ ] Trabajo en segundo plano para PDF/correo.

Criterio: se puede crear una OT, ver el PDF y consultarla en el historial sin
reiniciar la aplicación.

Fase 7 · CSV
------------

Objetivo: importar datos históricos y exportar reportes.

Archivos: ``servicios/exportacion_csv.rs``.

Tareas:

- [ ] Importar máquinas.
- [ ] Importar historial tolerando folios antiguos.
- [ ] Exportar OT filtradas.
- [ ] Prueba de ida y vuelta.

Criterio: exportar 10 OT y reimportarlas en una base limpia conserva los datos
clave.

Fase 8 · Endurecimiento
-----------------------

- [ ] Revisar ``cargo clippy -- -D warnings``.
- [ ] Revisar ``cargo fmt --check``.
- [ ] Añadir pruebas de errores (base bloqueada, PDF sin logo, correo caído).
- [ ] Documentar copias de seguridad de la base.
- [ ] Revisar que no haya secretos ni datos personales en el repositorio.
- [ ] Actualizar README y bitácora.

11. Pruebas
===========

Unitarias (sin E/S)
-------------------

- Validación de máquina, técnico y OT.
- Formato y parseo de folios (incluido código con guiones y secuencia 999).
- Normalización de puestos y nombres de máquina.
- Fechas: cambio de día y horario de verano en ``America/Mazatlan``.
- ``stock_bajo`` y validación de stock.

Integración (SQLite en memoria)
-------------------------------

- Migraciones en base nueva y doble aplicación.
- CRUD de cada repositorio.
- Folio único con varias inserciones.
- Rollback al fallar una actividad.
- Cierre de OT y actualización de estado.
- Exportación/importación CSV.

PDF y correo
------------

- PDF generado en memoria; comprobar cabecera y tamaño.
- Mensaje de correo construido con adjunto; no enviar.
- Error claro si faltan credenciales.

Manuales
--------

- Crear una OT con logo y sin logo.
- Abrir el PDF y revisar acentos, casillas y firmas.
- Enviar a la cuenta de prueba y abrir el adjunto.
- Cerrar la aplicación y comprobar que la OT sigue en el historial.

Comandos
--------

.. code-block:: bash

   cd Rust_Main
   cargo fmt
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test
   cargo run

12. Seguridad y privacidad
==========================

Credenciales del notebook
-------------------------

El notebook contiene un usuario y una contraseña de aplicación de Gmail en
texto plano (celda 52). **No los copies a este proyecto.** Además:

1. Revoca esa contraseña de aplicación en la cuenta de Google.
2. Genera una nueva y guárdala solo en ``.env``.
3. Si el notebook se compartió, considera la credencial comprometida.
4. No la incluyas en capturas, logs, issues ni en la bitácora.

Datos personales
----------------

- El notebook incluye nombres de técnicos, supervisores y firmantes. No los
  uses como datos semilla.
- ``datos/`` (base y PDFs) está ignorado por git, pero igualmente puede contener
  información sensible: limita el acceso y haz copias seguras.
- Los logs no deben incluir correos completos ni cuerpos de mensajes.

SQL y archivos
--------------

- Usa siempre parámetros enlazados (``?1``, ``params!``); nunca concatenes
  valores en el SQL.
- Valida rutas de PDF para que no salgan de ``datos/ordenes_trabajo``.
- No ejecutes como administrador.
- Haz copia de la base antes de una migración en producción.

13. Comandos útiles
===================

.. code-block:: bash

   # Estado del proyecto
   cargo metadata --no-deps
   cargo tree

   # Calidad
   cargo fmt --check
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test

   # Ejecutar
   cargo run

   # Documentación local
   cargo doc --no-deps --open

   # Inspeccionar la base (si sqlite3 está instalado)
   sqlite3 datos/mantenimiento_preventivo.db ".tables"
   sqlite3 datos/mantenimiento_preventivo.db "PRAGMA user_version;"

Si necesitas actualizar una dependencia:

.. code-block:: bash

   cargo add <crate> --dry-run
   cargo update -p <crate>

No actualices todas las dependencias a la vez sin ejecutar las pruebas.

14. Criterios de aceptación
===========================

La primera versión está terminada cuando:

- [ ] ``cargo fmt --check``, ``cargo clippy -- -D warnings`` y ``cargo test``
      pasan.
- [ ] La aplicación arranca con una base nueva y crea las tablas.
- [ ] Se pueden dar de alta máquinas, técnicos, supervisores y planes.
- [ ] Se crea una OT con folio único y actividades sugeridas.
- [ ] El PDF se genera con logo, datos, actividades, firmas y pie.
- [ ] La OT queda en SQLite y se ve en el historial.
- [ ] El correo sale con el PDF adjunto (probado en modo de pruebas).
- [ ] Se puede reintentar el correo si falla.
- [ ] Se exporta el historial a CSV.
- [ ] No hay credenciales ni datos personales en el repositorio.
- [ ] La bitácora (``../docs/BITACORA_IA.md``) tiene una entrada por fase.

15. Referencias del notebook
============================

.. list-table::
   :header-rows: 1
   :widths: 15 85

   * - Celda
     - Contenido
   * - 10
     - Zona ``America/Mazatlan`` y funciones de fecha/hora.
   * - 13-18
     - Carga de técnicos, supervisores y máquinas; mapa puesto -> equipo.
   * - 21
     - Esquema SQLite original.
   * - 24-25
     - Migración CSV -> SQLite y base de prueba.
   * - 27, 30
     - Helpers ``escribir_db``, ``leer_db`` y ``leer_db_pandas``.
   * - 39
     - Generación de OT con ``MAX(folio)`` y tabla inexistente.
   * - 41-43
     - Flujo CSV antiguo y selección de carpetas.
   * - 44
     - Campos y firmas del formato.
   * - 46
     - ``areas_tecnicos``.
   * - 47
     - ``procedimientos_inspeccion`` (10 listas).
   * - 48
     - ``personal_realiza`` (interno/externo).
   * - 52
     - Envío de correo (contiene credenciales: no copiar).
   * - 53
     - GUI de ipywidgets y validaciones.
   * - 55
     - Semilla de 9 máquinas.
   * - 57
     - Clase ``OT(FPDF)`` y formato del PDF.
   * - 58
     - Captura de la interfaz Tkinter (sin código útil).

Apéndice A · Variables de entorno
=================================

.. list-table::
   :header-rows: 1
   :widths: 28 18 54

   * - Variable
     - Obligatoria
     - Uso
   * - ``APP_ZONA_HORARIA``
     - Sí
     - Zona IANA; por defecto ``America/Mazatlan``.
   * - ``APP_RUTA_DB``
     - Sí
     - Ruta de la base; por defecto ``datos/mantenimiento_preventivo.db``.
   * - ``APP_RUTA_PDFS``
     - Sí
     - Carpeta de PDFs; por defecto ``datos/ordenes_trabajo``.
   * - ``APP_RUTA_LOGO``
     - No
     - Logo del encabezado; por defecto ``assets/imagenes/logo.png``.
   * - ``APP_SMTP_HOST``
     - Para correo
     - Servidor SMTP (``smtp.gmail.com``).
   * - ``APP_SMTP_PUERTO``
     - Para correo
     - Puerto (``587`` con STARTTLS).
   * - ``APP_SMTP_USUARIO``
     - Para correo
     - Usuario SMTP.
   * - ``APP_SMTP_PASSWORD``
     - Para correo
     - Contraseña de aplicación; nunca se registra.
   * - ``APP_CORREO_REMITENTE``
     - Para correo
     - Remitente visible.
   * - ``APP_CORREO_PRUEBAS``
     - No
     - Redirige todos los correos a esta cuenta.
   * - ``RUST_LOG``
     - No
     - Nivel de logs (``info`` por defecto).

Apéndice B · Solución de problemas
==================================

No hay autocompletado
---------------------

1. ``cargo metadata --no-deps`` en ``Rust_Main``.
2. **Rust Analyzer: Restart Server**; si cambiaste ``linkedProjects``,
   **Developer: Reload Window**.
3. Revisa el canal de salida **Rust Analyzer**.
4. Confirma que el archivo está declarado en un ``mod.rs``.
5. Confirma que la extensión es ``rust-lang.rust-analyzer``.
6. Confirma que el idioma del editor es **Rust** y que el cursor no está dentro
   de un comentario. Prueba ``Ctrl+Espacio`` en una línea de código.
7. Si el archivo es de otro crate, agrégalo a ``linkedProjects`` y reinicia.

Error al compilar ``eframe`` en Linux
-------------------------------------

Faltan bibliotecas de desarrollo. Instala las del apartado 3 y vuelve a ejecutar
``cargo check``. En Wayland también puede faltar ``libxkbcommon-dev``.

Error de enlace con SQLite
--------------------------

La feature ``bundled`` compila SQLite; no debería faltar nada. Si aparece un
error de enlazado, revisa que no haya una versión antigua de ``libsqlite3``
forzada por otro crate del workspace.

Gmail rechaza la autenticación
------------------------------

- Usa contraseña de aplicación, no la contraseña normal.
- Activa verificación en dos pasos.
- Comprueba que el remitente coincide con el usuario.
- Si la cuenta es institucional, puede requerir un servidor SMTP distinto.

La base está bloqueada
----------------------

SQLite permite un escritor a la vez. Configura ``busy_timeout`` y evita mantener
transacciones abiertas mientras se espera al usuario o se envía correo. El envío
de correo va fuera de la transacción.

El PDF no muestra acentos
-------------------------

La fuente incorporada no cubre todos los glifos. Usa una fuente TrueType con
soporte latino o revisa la codificación de printpdf. Prueba con ``á``, ``é``,
``ñ`` y ``ü``.

Apéndice C · Orden sugerido de la primera semana
================================================

1. Día 1: fases 1 y 2; base con datos semilla.
2. Día 2: fase 3; crear OT sin PDF.
3. Día 3: fase 4; PDF revisado contra el formato del notebook.
4. Día 4: fase 5; correo en modo de pruebas.
5. Día 5: fase 6; pantalla "Nueva OT" y "Historial".
6. Día 6: fase 6; catálogos y pulido.
7. Día 7: fase 7 y 8; CSV, pruebas y documentación.

Este orden es una sugerencia: lo importante es no construir la GUI antes de que
los servicios estén probados.
