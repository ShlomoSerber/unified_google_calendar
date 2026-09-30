# Referencia histórica: calendar.google.com medido el 2026-09-14

Esta carpeta guarda las notas de las mediciones que se hicieron sobre calendar.google.com durante
la fase de réplica pixel a pixel (`docs/04-fidelidad-visual.md`, histórico): una nota
`<componente>.md` por componente con lo observado, más `animations.md` y `scrollbars.md` con las
transiciones y barras de desplazamiento medidas.

Los volcados JSON (árbol de nodos y estilos computados de Google y de la app, la paleta y los tokens
`--gm3-*`) se borraron del repositorio y de su historial el 2026-09-30, porque se habían tomado sobre
una cuenta real y contenían sus datos (`docs/99-decisiones.md`, entrada 2026-09-30). Las notas que
citan un `*.json` se refieren a esos archivos.

**No rige nada.** Desde el 2026-09-16 la app sigue el sistema Material 3 de
`docs/11-material3.md` y todo valor visual sale de `docs/design/m3/theme.json`
(`docs/99-decisiones.md`, entrada "Transición a Material 3 total"). Nadie lee estos archivos para
decidir un valor; se conservan como registro de cómo era Google Calendar ese día. Las capturas PNG
nunca estuvieron en git y se borraron del disco al cerrar la transición (M5-T1).
