# acrojs-viewer — Roadmap

> Living document: the sequenced queue of phases. The hand-off to `/plan`, which
> picks the next phase, creates its spec + issues, and links them back here.
> No status markers — progress lives in the GitHub issues and milestones each
> phase links to. Specs (created by `/plan`) carry no lifecycle state either;
> a spec is "accepted" once merged on the default branch with a milestone and
> issues.

## Phase overview

| Phase | Name | Spec | Milestone |
|---|---|---|---|
| 1 | Engine bring-up & page rendering | [spec](specs/spec-engine-bringup.md) | [#1](https://github.com/pmuehlroth-mw/acrojs-viewer/milestone/1) |
| 2 | Interactive form-fill + JS execution core | — | — |
| 3 | Calc fidelity validation vs Adobe | — | — |
| 4 | Save / load filled PDFs (**MVP complete**) | — | — |
| 5 | Visual fidelity: icons & runtime highlight | — | — |
| 6 | Dialogs & menus (execDialog / popUpMenu) | — | — |
| 7 | Templates & dynamic pages | — | — |
| 8 | Import/export & packaging (AppImage/Flatpak) | — | — |

**MVP** = Phases 1–4: open the sheet, fill fields, all calculations run and match
Adobe on the sample set, and the filled sheet saves/reopens. This is the
"calculate + display first" target.

Phases 5–8 are progressive gap-fill toward fuller MPMB parity, ordered by the
measured API-usage frequency in `docs/prior-art.md`.

## North star

A Linux TTRPG player opens their MPMB character sheet, fills it in, and every
calculated number is correct — with no Adobe, no Wine, and no VM.
