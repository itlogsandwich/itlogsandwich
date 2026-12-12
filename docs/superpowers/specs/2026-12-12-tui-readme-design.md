# TUI Profile README — Design

Date: 2026-12-12
Repo: `itlogsandwich/itlogsandwich` (GitHub profile README repo)

## Intent

Replace the current HTML-ish README with a profile that *is* a Rust TUI. The goal is
aesthetic and intrigue, not information: recruiters get the resume elsewhere. A visitor
should see something eerie and alive, and the curious ones should be rewarded for
cloning and running it.

Keep the existing style: an SCP-like redacted dossier — `[Do not perceive me.]`,
`Subject Name: ███ Hansen ███`, `Subject Class: █████`, `Status: Barely Surviving`.

## Goals

- A real `ratatui` app in this repo that renders the redacted dossier with motion:
  redaction bars that flicker, fields that decrypt character by character, a glitching
  status line.
- An animated GIF of that app, recorded automatically, shown on the profile.
- Running it locally (`cargo run`) gives an interactive version with a little more to
  find than the GIF shows.

## Non-goals

- Resume content, skill lists, contact details, job titles.
- GitHub stats cards, streak widgets, language bars, badges.
- Publishing to crates.io.

## Anti-goals (failure even if it works)

- Looks like a generic "dev profile template".
- GIF is blurry, huge (> ~5 MB), or so long nobody watches it through.
- The Action commits in a loop or breaks the README with a missing image.

## Constraints

- GitHub READMEs render no JS/CSS and strip `class` attributes; only images move.
- Recording runs on GitHub Actions (Linux). Local dev is Windows; the app must work in
  Windows Terminal too (crossterm handles this).
- Rust toolchain is available locally (1.98).

## Approaches considered

- **A. ratatui app recorded to GIF via VHS in a GitHub Action — chosen.** Real terminal
  feel, least custom code, the repo becomes a runnable Rust project. Trade-off: GIF is
  somewhat soft and heavier than SVG.
- **B. ratatui renders to an in-memory buffer, custom Rust converts it to animated SVG.**
  Crisp and tiny, but ~100 lines of converter code and animation limited to scripted CSS.
  Kept as the fallback if the GIF quality disappoints; the app stays the same.
- **C. ASCII art in a code block.** Rejected: fake, no colour, doesn't show Rust.

## Design

### Repo layout

```
Cargo.toml              # bin crate, deps: ratatui (+ its crossterm backend) only
src/main.rs             # terminal setup/teardown, event loop, tabs
src/effects.rs          # pure fns: decrypt(text, progress), glitch(text, seed) + tests
demo.tape               # VHS script that drives the app
assets/demo.gif         # generated, committed by the Action
.github/workflows/record.yml
README.md
```

Builder's call: whether `effects.rs` is a separate file or stays in `main.rs`.

### The app

- Full-screen dossier, monochrome with a single red accent (classified-file feel).
- **Boot sequence** (~2 s): `ACCESSING FILE ███-████ …` with a progress bar, then
  `ACCESS GRANTED` (or a brief fake `ACCESS DENIED` → retry, builder's call).
- **Dossier view** with three tabs, switched by `1`/`2`/`3` or `←`/`→`:
  1. **Profile** — the existing fields. Field values decrypt from random glyphs into
     their final text; redaction bars occasionally flicker to show random glyphs for a
     frame or two, never the real text.
  2. **Containment Notes** — Rust-flavoured lore, e.g.
     - "Subject exhibits compulsive urge to rewrite things in Rust."
     - "Has negotiated a ceasefire with the borrow checker. Terms unknown."
     - "`unsafe` blocks on record: 0 (subject's claim, unverified)."
     - "Do not ask the subject about lifetimes after midnight."
  3. **Incident Log** — a few timestamped log lines in the same tone.
  Text above is placeholder; the owner will edit it — keep all copy in one place
  (a `const` block) so it's trivially editable.
- **Status line** at the bottom: `Status: Barely Surviving` with periodic glitch.
- **Hidden key** (local only, not shown in the GIF): pressing `p` ("perceive") shows a
  short secret message / extra redacted entry. A footer hint `[q] quit` only — the secret
  key is not advertised.
- `q` / `Esc` quits and restores the terminal cleanly, including on panic.
- Randomness: a tiny xorshift seeded from time — no `rand` dependency.
- Tick rate ~30 fps for animation; layout adapts to terminal size, with a minimum size
  message if too small.

### Recording (`demo.tape`)

- Builds are done by the workflow; the tape runs `./target/release/<bin>` with the
  launch command hidden (`Hide`/`Show`).
- Shows: boot → Profile decrypting → tab 2 → tab 3 → back to 1 → `q`. Never presses `p`.
- Target ~15 s, ~1000×600, dark theme, readable font size. Size budget < 5 MB; lower
  framerate / dimensions if over.

### Action (`.github/workflows/record.yml`)

- Triggers: `push` to `main` with `paths` filtered to `src/**`, `Cargo.*`, `demo.tape`
  (so committing the GIF cannot retrigger it), plus `workflow_dispatch`.
- Steps: checkout → Rust toolchain → `cargo build --release` → `charmbracelet/vhs-action`
  → commit `assets/demo.gif` if changed.
- `permissions: contents: write`.

### README

- Centered `<img src="assets/demo.gif">` with a cryptic alt text.
- One line under it, e.g. `` `git clone … && cargo run` — if you must. ``
- Old HTML and the template comment are removed.
- First GIF: generated by running the workflow once (`workflow_dispatch`) after merge,
  so the README never ships pointing at a missing file — or generated locally via WSL/
  Docker VHS if the owner prefers (builder's call).

### Verification

- Unit tests for `decrypt` (progress 0 → all glyphs, 1 → exact text, length preserved)
  and `glitch` (length preserved, never reveals hidden text).
- `cargo run` manually in Windows Terminal: tabs, `p`, `q`, resize, clean exit.
- Action run produces a GIF under the size budget that renders on the profile.

## Calls made after review

- **Redacted values are never in the source.** The repo is public, so redactions are
  stored as bar lengths only. Anything `p` reveals must be text the owner is happy to
  publish. `glitch` tests therefore check length and glyph set, not "hidden text".
- Action: `concurrency` group, rebase before push, `github-actions[bot]` identity,
  commit message includes `[skip ci]`.
- If `main` is branch-protected, the bot push fails — owner must allow Actions to write
  or the workflow must open a PR instead (check before first run).
- Edition 2021, `rust-version` set to the ratatui MSRV so visitors get a clear error.
- Filter crossterm key events to `KeyEventKind::Press` (Windows sends press+release).
- GIF loops forever; if over budget, reduce glitch noise density before cutting length.

## Left to the builder

File split, exact colours/glyph set, exact copy (placeholder until owner edits), boot
sequence details, VHS theme/font.
