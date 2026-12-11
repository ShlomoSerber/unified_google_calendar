# 10 — Mantenimiento: cómo trabajar y depurar

El proyecto está en mantenimiento: el usuario usa la app instalada, reporta lo que ve y quien implementa lo corrige. El estado, los pendientes y las limitaciones conocidas están en `docs/STATUS.md`. Este documento dice cómo trabajar sin molestar al usuario.

## 1. Cómo se trabaja

- Cada reporte del usuario se trata como una tarea: reproducir, corregir, test, checks, commit. Los commits usan `fix: <resumen>`, `docs: <resumen>` o `chore: <resumen>` en inglés.
- Las reglas de `CLAUDE.md` valen enteras: ningún valor fuera de `theme.json`, los documentos se actualizan en el mismo commit que el código, sin dependencias nuevas fuera de `02` sección 1, sin funciones de versión 2, sin `sudo`, sin tocar los calendarios reales del usuario.
- Antes de cada commit: `cargo clippy -D warnings`, `cargo test`, `npm run lint && npm run typecheck && npm test`, `node scripts/check-tokens.mjs`, `bash scripts/check-private.sh` (corre solo como hook de pre-commit tras `git config core.hooksPath .githooks`). Si el cambio toca la UI, además `bash scripts/check-m3.sh` y una mirada en Xvfb en claro y oscuro (sección 2).
- Un cambio de comportamiento acordado con el usuario que contradiga `01` a `07` u `11` se escribe primero en ese documento, como estado vigente, y después en el código.

## 2. Reproducir y depurar sin tocar el escritorio del usuario

Reglas fijas, pedidas por el usuario:

- Nunca lanzar la app en su display. Si él no tiene que hacer nada en la app, no quiere verla. Los arranques van a un Xvfb propio.
- Nunca compilar con la app de desarrollo abierta y siempre con `CARGO_BUILD_JOBS=2` (o `-j 2`). La máquina tiene unos 14 GB y ya hubo un cierre de terminal por falta de memoria.
- Matar procesos por PID con `pgrep -f` y el truco del corchete, nunca con `pkill -f`: `pkill -f` coincide con la propia línea de comandos del shell y lo mata.

```bash
export PATH="$HOME/.cargo/bin:$PATH"

# Binario de desarrollo (una vez por cambio en Rust)
CARGO_BUILD_JOBS=2 cargo build --manifest-path src-tauri/Cargo.toml

# Display privado y app en modo desarrollo (Vite en 5173 + binario debug)
Xvfb :150 -screen 0 1440x900x24 -nolisten tcp &
(npx vite --port 5173 --strictPort &)
# GDK_BACKEND=x11 y sin WAYLAND_DISPLAY: si no, GTK ignora DISPLAY y la ventana sale en el
# escritorio del usuario. GTK_THEME=Adwaita:dark para el tema oscuro.
env -u WAYLAND_DISPLAY GDK_BACKEND=x11 DISPLAY=:150 src-tauri/target/debug/unified-google-calendar &

# Captura de pantalla y logs
DISPLAY=:150 scrot -o /tmp/claude-1000/shot.png
tail -n 100 ~/.local/share/unified-google-calendar/logs/app.$(date +%F).log

# Cierre limpio
kill $(pgrep -f "^src-tauri/target/debug/unified-google-calenda[r]") \
     $(pgrep -f "^node .*/vit[e]$") \
     $(pgrep -f "^Xvfb :15[0]")
```

La ventana tarda unos 25 s en aparecer en Xvfb (Vite compila al primer pedido); `xdotool search --onlyvisible --name 'Unified Google Calendar'` dice cuándo está. Para interactuar: `xdotool mousemove X Y click 1`, `xdotool type`, `xdotool key Escape`; `scrot` captura. Vite recarga la página con cada cambio del frontend; un cambio de `vite.config.ts` reinicia el servidor y deja al webview en una página de error: hay que relanzar el binario.

Datos del usuario que se pueden leer para diagnosticar, nunca modificar a mano ni volcar en logs o commits:

| Ruta | Uso al depurar |
|---|---|
| `~/.local/share/unified-google-calendar/logs/app.<AAAA-MM-DD>.log` | Primer lugar donde mirar. Rotación diaria, 7 archivos. |
| `~/.local/share/unified-google-calendar/data.db` | Consultar con `sqlite3` en modo solo lectura (`-readonly`). Las tablas están en `03`. |
| `~/.local/share/unified-google-calendar/tokens.bin` | Cifrado. Contiene tokens OAuth y la URL secreta del iCal. No abrir. |
| `~/.config/unified-google-calendar/oauth.json` | Client id y secret del usuario. No leer al repo ni mostrar. |
| `~/.local/share/dev.solodev.unifiedgooglecalendar/` | Caché y almacenamiento de WebKit, en una carpeta con el nombre del identificador de Tauri. La app no guarda datos propios ahí; se puede borrar con la app cerrada. |

La app instalada (`/usr/bin/unified-google-calendar`) y el binario de desarrollo comparten esas rutas por defecto, y las dos usan `tauri-plugin-single-instance` y el puerto 8080 del webhook. Mientras el usuario tenga la app abierta, la instancia de depuración arranca con directorios propios para no pisar sus datos ni su puerto:

```bash
XDG_CONFIG_HOME=/tmp/claude-1000/ugc-debug/config XDG_DATA_HOME=/tmp/claude-1000/ugc-debug/data \
  env -u WAYLAND_DISPLAY GDK_BACKEND=x11 DISPLAY=:150 dbus-run-session -- src-tauri/target/debug/unified-google-calendar &
```

`dbus-run-session` hace falta porque `tauri-plugin-single-instance` toma el nombre `dev.solodev.unifiedgooglecalendar` en el bus de sesión: sin bus propio, el segundo proceso solo muestra la ventana de la instancia instalada y termina. Con bus propio esa instancia no ve GNOME (notificaciones, Online Accounts, EDS); para depurar eso, el usuario cierra su app primero.

Esa instancia empieza vacía, con el calendario local "Personal": crear ahí los eventos de prueba desde el formulario (o con un `import('./ipc')` temporal en `main.tsx` que llame a `ipc.createEvent`, quitado antes del commit). Copiar `oauth.json` al `XDG_CONFIG_HOME` de prueba solo si hace falta una cuenta Google, y agregar entonces una cuenta Google de prueba con el calendario "UGC Fixtures" desde la propia app (el navegador del login se abre en `:150`). Para reproducir un bug con los datos reales del usuario, él cierra antes la app desde la bandeja y avisa; nunca lanzarla con sus datos mientras la instalada corre.

### Wayland sin tocar la pantalla del usuario

Xvfb es X11 y no reproduce lo que depende de Wayland (la barra de título de `tao`, por ejemplo). Para eso se corre un GNOME Shell headless dentro de `dbus-run-session`, con `gnome-shell --headless --wayland --no-x11 --virtual-monitor 1920x1200 --wayland-display ugc-wl`, y la app con `WAYLAND_DISPLAY=ugc-wl GDK_BACKEND=wayland` y `HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME` apuntando a un directorio de prueba. El puntero se mueve con `org.gnome.Mutter.RemoteDesktop` (`NotifyPointerMotionAbsolute` sobre un stream de `org.gnome.Mutter.ScreenCast` creado con `remote-desktop-session-id`; el movimiento relativo no cae donde se espera) y la captura sale del nodo PipeWire del stream con `gst-launch-1.0 pipewiresrc path=<nodo> num-buffers=1 ! videoconvert ! pngenc`. La sesión de RemoteDesktop muere cuando termina el proceso que la creó: hay que manejarla desde un solo script (Python con `Gio`), no con `gdbus call` sueltos. El Shell headless carga las extensiones del usuario (dock, íconos del escritorio), así que las capturas muestran su escritorio: quedan en el scratchpad y se borran. Una ventana lanzada desde un script arranca sin foco y su primer clic solo la enfoca.

## 3. Revisar la UI

Para revisar la interfaz: la app en el Xvfb privado (sección 2), capturas en claro y en oscuro (`GTK_THEME=Adwaita:dark` al lanzar el binario), leídas con la herramienta de imágenes y comparadas con `docs/11-material3.md` sección 7 y `docs/design/m3/mockup.html`. Estados de hover y presión con `xdotool mousemove` y `mousedown`/`mouseup`. `bash scripts/check-m3.sh` verifica que los generados coincidan con `theme.json`, que ninguna hoja tenga literales y que no vuelva nada de la réplica.

## 4. Reinstalar tras un cambio

```bash
TAURI_LINUX_AYATANA_APPINDICATOR=1 CARGO_BUILD_JOBS=2 npm run tauri build -- --bundles deb
bash scripts/bump-version.sh <x.y.z>   # solo si cambia la versión
```

El `sudo apt install "./src-tauri/target/release/bundle/deb/..."` lo corre el usuario. El build de release tarda varios minutos y usa `lto` con `codegen-units = 1`; no lanzarlo con otra compilación en curso.
