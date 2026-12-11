---
paths:
  - "docs/**"
---

# Documentation rules

- Docs describe the app as it is now. When a change alters what a document says, rewrite that document to the new state in the same commit as the code. No decision logs, changelogs, dates of past changes or "previously it was X" notes: git history keeps that.
- Project state (delivered version, pending user steps, known limitations, RAM figure) lives only in `docs/STATUS.md`.
- Documents are in Spanish. Code identifiers, commands and API names stay verbatim in English.
- `docs/research/` is read-only reference material with source URLs. Do not edit.
- Every claim about an external API added to the docs must cite a URL, as the research reports do.
