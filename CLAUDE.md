# Unified Google Calendar

Desktop app for Ubuntu that shows several Google accounts, read-only iCal calendars and local personal events in one calendar. Tauri 2 + Rust backend, React 19 + TypeScript frontend with Material 3 (`@material/web`), SQLite, Google Calendar API v3, push through Tailscale Funnel, mirror into GNOME's calendar panel via Evolution Data Server.

The app is in maintenance: the user runs the installed `.deb` and reports what they see.

## Read before doing anything

1. `docs/STATUS.md`: delivered version, pending user steps, known limitations.
2. `docs/00-indice.md`: what each document covers.
3. `docs/01-requisitos.md`: scope. Anything listed as "versión 2" is out of scope, even if it looks easy.
4. `docs/02-arquitectura.md`: stack, IPC contract, RAM budget, security, module contracts.
5. `docs/11-material3.md` for any UI work; `docs/10-mantenimiento.md` for how to run and debug off the user's display.

Then read the documents the change touches.

## Non-negotiable rules

- **Docs are the spec and describe the current state.** A change that alters what a document says updates that document in the same commit. No decision logs, changelogs or history notes (`.claude/rules/docs.md`).
- **No invented UI values.** Every size, color, font, radius, shadow and duration is a `var(--md-sys-*)`, `var(--ugc-*)` or `<md-*>` attribute from `docs/design/m3/theme.json` through `node scripts/gen-m3-tokens.mjs` (`.claude/rules/design-tokens.md`).
- **No new dependencies** beyond `docs/02-arquitectura.md` section 1 and `docs/11` section 2 unless you add them there first, with the reason.
- **No product code for version-2 features** (`docs/01`). Focus rings and menu keyboard navigation from `@material/web` are not "keyboard shortcuts". The app does not register itself to start at login; `--background` exists for the user's own startup entry.
- **Never run `sudo`, `apt`, `tailscale`, or anything that changes system state.** Ask the user to run it and paste the output. Never modify `~/.config/goa-1.0` or Evolution sources that are not `ugc-*`, except through the app flows of `docs/06`.
- **Never act on the user's real Google calendars.** Verify with the local calendar (account `local`) or the debug instance's own data directory. Never send invitations to real people.
- **No real people, accounts or clients in the repository.** The repository is public. Use `someone@example.com`, the fictional companies Acme, Globex and Initech, and the Meet code `abc-defg-hij`. Never commit a dump or screenshot taken from a real account. `bash scripts/check-private.sh` enforces it (pre-commit hook after `git config core.hooksPath .githooks`, CI, and the local untracked `.private-denylist`).
- **Tokens and secrets** never reach the webview, logs, fixtures or commits. `~/.config/unified-google-calendar/oauth.json` is user-owned.
- **IPC types are mirrored by hand** in `src-tauri/src/commands/types.rs` and `src/types/ipc.ts`. Every change updates both and regenerates fixtures with `cargo test`.
- **Never launch the app on the user's display** and never compile while an app instance is open. Use a private Xvfb (`docs/10` section 2), `CARGO_BUILD_JOBS=2`, and kill processes by PID (`pgrep -f` with the bracket trick), never `pkill -f`.
- **No dead bytes on disk.** Build caches stay (`src-tauri/target/`, `node_modules`, Vite's cache). After a `rustup update` or a `Cargo.lock` change, run `cargo clean --manifest-path src-tauri/Cargo.toml --profile dev` once the new build works. Scratch files, screenshots and logs never stay in the repo.

## Commands

```bash
npm run tauri dev                         # dev mode (Vite + Rust); never on the user's display
TAURI_LINUX_AYATANA_APPINDICATOR=1 CARGO_BUILD_JOBS=2 npm run tauri build -- --bundles deb
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml   # CARGO_BUILD_JOBS=2, dev app closed
npm run lint && npm run typecheck && npm test
node scripts/gen-m3-tokens.mjs && node scripts/check-tokens.mjs
bash scripts/check-m3.sh                  # UI gate; run after any UI change
bash scripts/check-private.sh             # privacy gate
bash scripts/measure-ram.sh               # PSS of the running app processes
bash scripts/check-eds.sh                 # Evolution Data Server mirror
bash scripts/bump-version.sh x.y.z        # same version in package.json, tauri.conf.json, Cargo.toml
```

## Working protocol

1. Reproduce the report, then fix it with tests. Run the checks above.
2. If the change is visible, run the app on Xvfb, take screenshots in light and dark, look at them, and fix before committing.
3. Update the affected docs and `docs/STATUS.md` in the same commit. Commit messages in English: `fix:`, `docs:` or `chore:` plus a short summary.
4. Every delivery bumps the version; tell the user the `.deb` path and that they must Quit the app from the tray before installing.

## Conventions

- Code and comments in English; docs in Spanish.
- Rust: `rustfmt`, `clippy -D warnings`, `thiserror` for `AppError`, `tracing` for logs, no `unwrap()` outside tests, database access only through `db::call`.
- TypeScript: `strict`, no `any`, one functional component per file, plain `.css` next to it with only `var(--token)` values. `@material/web` elements are used from JSX as `docs/11` section 5 says.
- Tests: Rust unit tests next to the code, integration tests in `src-tauri/tests/` with `wiremock`. Frontend tests with `vitest`; `src/m3/register.ts` is mocked in `vitest.setup.ts`.
- Dates: UTC integers in Rust and SQLite, IANA zone names as strings. The frontend formats with `date-fns` and never expands recurrences.
- Errors shown to the user are full English sentences that say what happened and what to do.
- Repository map: `docs/02-arquitectura.md` section 4. API research with sources: `docs/research/`.
