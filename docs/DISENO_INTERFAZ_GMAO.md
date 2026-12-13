# Concepto de interfaz — Sistema GMAO

**Estado:** propuesta visual previa a la implementación.  
**Alcance:** referencia de diseño; no contiene código ni lógica de negocio.  
**Pantalla principal:** Nueva Orden de Trabajo.

![Concepto visual de la interfaz GMAO](interfaz_gmao_concepto.png)

> **Nota:** la generación de la imagen falló porque el proveedor agotó su cuota gratuita. El documento queda con la referencia visual y la imagen se generará en esta misma carpeta cuando la cuota esté disponible.
>
> Imagen conceptual generada por IA. La disposición, la jerarquía y el estilo son la referencia; los textos exactos y algunos detalles pueden variar al implementarse.

---

## 1. Objetivo visual

Transmitir **orden, control y confianza**. No debe parecer un formulario improvisado ni una página web genérica, sino una herramienta de trabajo profesional para mantenimiento industrial.

La interfaz debe sentirse:

- Limpia.
- Sobria.
- Rápida de leer.
- Cómoda para trabajar muchas horas.
- Clara incluso para alguien que no usa el sistema a diario.

---

## 2. Principios de diseño

1. **Una acción principal por pantalla.** En “Nueva OT”, el botón principal es **Generar OT**.
2. **Jerarquía clara.** Título, secciones y campos deben leerse en ese orden.
3. **Pocos colores.** Base neutra, un color principal y un acento para advertencias.
4. **Espacio para respirar.** Márgenes amplios; nada amontonado.
5. **Componentes consistentes.** Los mismos botones, campos y tarjetas en todo el sistema.
6. **La estética no oculta la función.** Lo bonito debe ayudar a trabajar, no distraer.
7. **Nada de sombras exageradas ni gradientes llamativos.** Bordes suaves y contraste bien cuidado.

---

## 3. Estructura general

La aplicación se piensa como una ventana de escritorio, no como una página web.

```text
┌──────────────────────────────────────────────────────────────┐
│ Barra superior: logo, título, búsqueda, notificaciones, usuario │
├──────────────┬───────────────────────────────────────────────┤
│              │ Encabezado de pantalla                        │
│  Barra       │ Título + subtítulo + estado                   │
│  lateral     │                                               │
│  oscura      │ ┌──────────────────────┬────────────────────┐ │
│              │ │ Datos generales      │ Programación       │ │
│  Inicio      │ │                      │                    │ │
│  Nueva OT    │ │ Campos del formulario│ Fecha / prioridad  │ │
│  Historial   │ │                      │ Resumen de la OT   │ │
│  Catálogos   │ ├──────────────────────┴────────────────────┤ │
│  Almacén     │ │ Actividades de inspección                 │ │
│  Config.     │ ├───────────────────────────────────────────┤ │
│              │ │ Observaciones                             │ │
│              │ ├───────────────────────────────────────────┤ │
│              │ │ Cancelar   Guardar borrador   Generar OT  │ │
└──────────────┴───────────────────────────────────────────────┘
```

### Barra lateral

- Fondo azul marino muy oscuro.
- Logo o marca pequeña en la parte superior.
- Íconos lineales acompañados de texto.
- Elemento activo con una barra o fondo tenue color turquesa.
- Perfil del usuario al final.

Opciones:

- Inicio
- Nueva OT
- Historial
- Catálogos
- Almacén
- Configuración

### Barra superior

- Título del sistema.
- Migas de pan: `Órdenes de trabajo / Nueva OT`.
- Búsqueda global discreta.
- Fecha actual.
- Notificaciones.
- Avatar del usuario.

---

## 4. Paleta propuesta

| Uso | Color | Hex |
|---|---|---|
| Fondo general | Gris muy claro | `#F4F6F8` |
| Superficie / tarjetas | Blanco | `#FFFFFF` |
| Texto principal | Azul casi negro | `#0F172A` |
| Texto secundario | Gris pizarra | `#64748B` |
| Barra lateral | Azul marino profundo | `#0B1220` |
| Color principal | Turquesa industrial | `#0F766E` |
| Principal hover | Turquesa oscuro | `#115E59` |
| Acento / advertencia | Ámbar | `#F59E0B` |
| Éxito | Verde | `#16A34A` |
| Error | Rojo | `#DC2626` |
| Bordes | Gris claro | `#E2E8F0` |

La mayor parte de la pantalla debe ser neutra. El turquesa se reserva para acciones principales y elementos activos. El ámbar se usa con moderación para prioridades o advertencias.

---

## 5. Tipografía y espaciado

- Tipografía principal: **Inter** o una sans-serif del sistema.
- Títulos: semibold, tamaño grande, bien jerarquizados.
- Texto de formulario: 14–15 px.
- Folio y códigos: tipografía monoespaciada para facilitar su lectura.
- Espaciado base: múltiplos de 8 px.
- Radio de tarjetas y campos: 8 px.
- Bordes: 1 px, suaves.
- Sombras: muy ligeras, solo para separar planos.

---

## 6. Pantalla “Nueva Orden de Trabajo”

### Encabezado

- Migas de pan.
- Título: **Nueva orden de trabajo**.
- Subtítulo: “Registra la actividad, asigna al personal y genera el documento”.
- Estado: píldora **Borrador**.
- Folio previsto visible, por ejemplo: `OT-SER-02-20261207-001`.

### Tarjeta “Datos generales”

Campos en dos columnas:

- Máquina.
- Tipo de mantenimiento.
- Departamento solicitante.
- Supervisor.
- Técnico que recibe.
- Personal que realiza.
- Interno / Externo.
- Prioridad.

La máquina seleccionada debe mostrar su código y nombre, no solo un texto largo.

### Tarjeta “Programación”

- Fecha.
- Hora.
- Prioridad.
- Horas estimadas.
- Resumen visual:
  - Folio.
  - Máquina.
  - Técnico.
  - Estado.

### Tarjeta “Actividades de inspección”

- Lista de actividades según el tipo de máquina.
- Checkboxes amplios y fáciles de pulsar.
- Dos columnas si hay muchas actividades.
- Acción secundaria: “Seleccionar todas”.
- Contador: “6 de 10 seleccionadas”.

### Tarjeta “Observaciones”

- Área de texto amplia.
- Texto de ayuda: “Describe hallazgos, condiciones especiales o instrucciones para el técnico”.

### Barra de acciones

Fija en la parte inferior:

- **Cancelar** (secundario, discreto).
- **Guardar borrador** (secundario).
- **Generar OT** (principal, turquesa).

El botón principal debe ser el más visible, pero no debe competir con el resto de la pantalla.

---

## 7. Estados y retroalimentación

La interfaz debe contemplar:

- **Vacío:** mensajes claros, no una tabla en blanco.
- **Cargando:** indicador discreto, sin bloquear toda la pantalla.
- **Error de validación:** mensaje junto al campo, no solo un aviso general.
- **Éxito:** confirmación breve con folio generado y acceso al PDF.
- **Error de envío:** la OT queda guardada; se informa que el correo falló y se permite reintentar.

Los mensajes deben ser humanos:

- “Selecciona una máquina.”
- “Agrega al menos una actividad.”
- “La OT se guardó, pero el correo no pudo enviarse.”

No usar mensajes técnicos crudos frente al usuario.

---

## 8. Accesibilidad y teclado

- Contraste suficiente entre texto y fondo.
- Etiquetas visibles en todos los campos.
- No depender solo del color para indicar errores.
- Foco visible al navegar con teclado.
- Orden lógico de tabulación.
- Botones con texto claro, no solo íconos.
- Mensajes de error asociados al campo correspondiente.

---

## 9. Notas para la implementación

- La interfaz vivirá en `src/interfaz/` y no contendrá SQL, PDF ni reglas de negocio.
- La pantalla llamará a un servicio; no construirá la OT por su cuenta.
- Conviene definir primero un pequeño sistema de diseño: colores, tipografía, espaciados y componentes.
- Con `egui` se puede lograr un acabado limpio usando un tema personalizado, íconos y componentes reutilizables.
- Si más adelante se busca un acabado tipo aplicación web moderna, evaluar `Tauri` antes de invertir en muchas pantallas.

---

## 10. Criterio de éxito visual

La pantalla se verá terminada cuando:

- Se entienda de inmediato qué hace.
- El botón principal sea obvio.
- No haya ruido visual innecesario.
- Los campos se lean sin esfuerzo.
- Se sienta como una herramienta profesional de mantenimiento.
- Un técnico pueda usarla sin explicación extensa.

---

**Siguiente paso:** usar esta referencia para definir el tema visual y los componentes de la GUI cuando se llegue a la fase de interfaz. No implementar todavía.
