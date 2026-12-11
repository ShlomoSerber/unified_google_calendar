# Estado

## Entrega vigente

- Versión 0.2.8, instalada como `.deb` en la máquina del usuario. El paquete queda en `src-tauri/target/release/bundle/deb/`.
- La UI es Material 3 (`11-material3.md`). Backend, sincronización, push, espejo de EDS, recordatorios y bandeja según `02` a `07`.
- Cuentas en la app del usuario: dos cuentas Google corporativas y un calendario iCal de solo lectura (Acme, publicado por un Apps Script a un gist secreto, con `X-GOOGLE-CONFERENCE`). La URL vive cifrada en `tokens.bin`. El Gmail personal queda para más adelante, por decisión del usuario.
- Sesión del usuario: Wayland, GPU AMD, dos monitores a escala 1.
- RAM en release sobre Xvfb con render por software (llvmpipe), sin cuentas Google, vista semana: 202.6 MB con la ventana abierta (77.6 MB el proceso Rust, 110.6 MB el WebKitWebProcess, 14.4 MB el WebKitNetworkProcess). Objetivo de `02` sección 6: 150 MB. Falta la cifra real con GPU.

## Pendiente del lado del usuario

1. Seguir usando la app y reportar lo que vea.
2. Responder el diálogo de Online Accounts la primera vez (`09` sección D).
3. Con la app en vista semana, correr `bash scripts/measure-ram.sh` en su sesión real (GPU) y pasar la tabla para actualizar la cifra de RAM de este documento.
4. Opcional: Tailscale Funnel y la URL pública en Settings (`09` sección B). Sin eso la app hace polling cada 60 s.

## Limitaciones conocidas

| Tema | Detalle | Dónde |
|---|---|---|
| RAM | 202.6 MB abierta contra 150 MB de objetivo (77.6 MB Rust, 110.6 MB WebKitWebProcess). Medido en Xvfb con llvmpipe, que suma `libLLVM` y `libgallium` al proceso Rust. Falta la cifra real con GPU. | |
| Hover y animaciones | Los componentes `@material/web` traen ripple, capa de estado y anillo de foco; los elementos propios (días, chips, filas) llevan `md-ripple` y `md-focus-ring`. Las transiciones de la app están en `theme.json` (`app_motion`). `prefers-reduced-motion` no se contempla (`docs/11` sección 10). | `docs/11`, secciones 8 y 10 |
| md-select con valor vacío | `md-outlined-select` no vuelve a resolver un `value` de cadena vacía cuando sus opciones se renderizan, y solo resuelve un valor contra opciones ya presentes en el DOM. Los "ninguno" usan el valor `none` y el select de repetición vuelve a fijar su valor en un efecto cuando aparece la opción personalizada. | `src/event/FullForm.tsx`, `src/app/SettingsDialog.tsx` |
| Renderer del webview | La app arranca con `WEBKIT_DISABLE_DMABUF_RENDERER=1` (`main.rs`) porque el renderer DMABUF dejaba el texto borroso en la sesión del usuario. Si en otra máquina hiciera falta el DMABUF, exportar la variable con `0` antes de lanzar la app. | |
| Meet en Acme | El feed iCal de Acme (Apps Script) no trae `X-GOOGLE-CONFERENCE`, ni LOCATION ni DESCRIPTION, así que el popup no puede mostrar el enlace de Meet. Arreglo del lado del script: emitir `X-GOOGLE-CONFERENCE:<hangoutLink>` (servicio avanzado de Calendar en Apps Script, `Calendar.Events.get(...).hangoutLink`) o al menos el enlace en DESCRIPTION; la app lo toma de cualquiera de los tres. | |
| Ícono del día | Bandeja y ventana lo reciben por Tauri; el dock lo lee de `~/.local/share/icons/hicolor/*/apps/unified-google-calendar.png`, que la app reescribe a medianoche. GNOME Shell solo vuelve a leer el tema cuando cambia el mtime de `~/.local/share/icons/hicolor`, así que `tray.rs` toca ese directorio después de escribir los PNG. El Shell lo detecta unos 5 s después de cualquier búsqueda de ícono. | |
| Deduplicación | Google oculta copias de un mismo evento invitado a varias cuentas de forma distinta a la app. | `03` sección 5 |
| Scrollbars | Se dejan las barras overlay de GTK sin estilo; estilizar `::-webkit-scrollbar` fuerza barras clásicas en WebKitGTK. La grilla de la semana es el único scroller vertical; la cabecera y la fila de todo el día quedan fijas encima. | |
| Popovers dentro de diálogos | El selector de fecha y los menús se posicionan con `position: fixed` calculado por JS porque WebKitGTK 2.50 no tiene Popover API ni anchor positioning; dentro de un `md-dialog` (top layer) funciona porque el diálogo no crea contexto de contención una vez terminada su animación. | `docs/11` sección 2, `src/event/DatePicker.tsx` |

| Undo | El snackbar no ofrece "Undo" tras guardar o borrar. | `docs/11` sección 7 |
| Etiqueta de la bandeja | La extensión AppIndicator de GNOME puede perder una actualización de la etiqueta y no la repinta hasta recibir un valor distinto; la app alterna un espacio de ancho cero por minuto para forzarlo. Si la etiqueta falta, comprobar con `busctl --user get-property :1.N /org/ayatana/NotificationItem/tray_icon_tray_app_main org.kde.StatusNotifierItem XAyatanaLabel` que la app la puso. | |
