# Unified Google Calendar — Índice de documentación

Los documentos describen la app tal como es hoy. Si un documento y el código se contradicen, uno de los dos está mal: se corrige el que no refleja lo acordado con el usuario, en el mismo commit.

| Archivo | Contenido |
|---|---|
| `STATUS.md` | Entrega vigente, pendientes del usuario, limitaciones conocidas y cifra de RAM. |
| `01-requisitos.md` | Qué hace la app y qué no (versión 2). |
| `02-arquitectura.md` | Stack, procesos, módulos, contrato IPC, RAM, seguridad, concurrencia, contratos de módulos en Rust. |
| `03-modelo-de-datos.md` | Esquema SQLite, mapeo con la Calendar API, recurrencias, deduplicación, mover entre cuentas. |
| `05-sincronizacion.md` | OAuth, sync tokens, push por Tailscale Funnel, polling de respaldo, calendarios iCal. |
| `06-integracion-gnome.md` | Notificaciones, bandeja e ícono del día, cerrar a segundo plano, espejo en Evolution Data Server. |
| `07-empaquetado.md` | Build del `.deb`, dependencias, instalación, desinstalación, primer arranque, ícono. |
| `09-setup-usuario.md` | Lo que hace el usuario a mano: proyecto en Google Cloud, Tailscale, Online Accounts. |
| `10-mantenimiento.md` | Cómo trabajar y depurar sin tocar el escritorio del usuario, revisar la UI y reinstalar. |
| `11-material3.md` | Sistema de diseño Material 3: tokens, tipografía, íconos, `@material/web` en React 19, componentes, reglas de CSS. |

`docs/research/` guarda los informes con fuentes de cada afirmación sobre APIs externas. `docs/design/m3/` guarda `theme.json` y el mockup de referencia.

## Harness de Claude Code

- `CLAUDE.md`: reglas del proyecto, comandos y convenciones.
- `.claude/rules/`: reglas por área que se cargan según el archivo tocado.
- `scripts/`: verificaciones automáticas (`check-m3.sh`, `check-private.sh`, `check-tokens.mjs`, `check-eds.sh`, `measure-ram.sh`).
