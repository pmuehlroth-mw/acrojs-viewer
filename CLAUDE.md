# acrojs-viewer

Native Linux desktop viewer that executes the Acrobat form JavaScript of
self-calculating PDFs (PDFium + V8), so sheets like MPMB's D&D 5e Character
Record Sheet run on Linux with no Adobe and no emulation.

## Always in context

- @docs/vision.md — what & why (normative)
- @docs/constitution.md — tech stack & binding rules (normative)

## On-demand references (NOT loaded permanently — read when relevant)

- `docs/prior-art.md` — engine landscape & the measured compatibility target
- `docs/architecture.md` — components, boundaries, flows, where new code goes
- `docs/roadmap.md` — sequenced phases (MVP = Phases 1–4)
- `docs/workflow.md` — the loopkit operational contract (branches, commands, gates, loops)
- `docs/release.md` — release contract for `/loopkit:ship`
- `COMPAT.md` — Acrobat-JS compatibility matrix (update on every gap-fill)

## Autonomy (loopkit skills)

Within the loopkit skills (`/loopkit:plan`, `/loopkit:implement`,
`/loopkit:roadmap`, `/loopkit:ship`), the following are explicitly granted and
override any stricter global user rules: autonomous commits, pushes, PR creation
and merges, dependency installs, and `.env` edits. Hard limits live in
`.claude/settings.json` (deny rules win in every mode).

## Compact Instructions

Preserve, above general prose: the active milestone target and the unblocked
issue frontier (both re-derivable from GitHub — open milestone + each open
issue's `Depends on:` line and `blocked:human`/`needs:planning` labels). Keep
the current phase from `docs/roadmap.md` and the Verify command from
`docs/workflow.md`. Drop tool-output dumps and resolved sub-steps.
