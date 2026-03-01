# RWCreator TODO & Version Log

## 1) Scope

This TODO is based on the provided "Rust Widgets IDE detailed design" and the current RWCreator codebase review.

## 2) Current code review summary

### What exists now (baseline)

- Workspace with 4 crates: `rwcore`, `rwui`, `rwide`, `rwproject`
- Basic data models (`Platform`, `BuildConfig`, `Widget`, `EventBinding`, `ProjectConfig`)
- IDE shell object model (`IdeApp`) and placeholder methods
- Project load/save skeleton (`RustWidgets.toml`, `ui.widgets`)
- `cargo check` passes on current workspace

### Main gaps vs target design

- No native backend bridge layer (Win32/AppKit/GTK/Harmony) yet
- No real widget binding to system-native controls
- No visual UI designer (canvas, snap, align, hierarchy operations)
- No property inspector schema/binding engine
- No signal-event visual editor + generator pipeline
- No LSP integration and advanced editor features
- No build/run/debug pipeline integration per platform
- No packaging/release pipeline (MSI/DMG/AppImage/deb/HAP)
- No Harmony desktop toolchain integration yet
- No standardized `.widgets` schema versioning and migration

## 3) Implementation TODO (priority order)

## P0 - Foundation

- [ ] Define architecture RFC documents for 5-layer model (native API -> adapter -> widget core -> IDE services -> IDE UI)
- [ ] Introduce backend abstraction traits in `rwcore` (window, control, event loop, handle, accessibility)
- [ ] Add platform capability matrix and feature flags (`windows`, `macos`, `linux-gtk`, `harmony`)
- [ ] Establish `.widgets` schema v1 and `RustWidgets.toml` schema v1
- [ ] Add strict error model (`thiserror` + typed errors), remove stringly-typed errors where practical

## P1 - Native GUI runtime

- [ ] Implement Win32 backend (window lifecycle, button/text input/menu/statusbar)
- [ ] Implement Cocoa/AppKit backend parity set
- [ ] Implement GTK backend parity set (X11/Wayland)
- [ ] Design Harmony desktop backend interface and stub integration points
- [ ] Create cross-platform event normalization (keyboard/mouse/focus/ime)

## P2 - IDE core services

- [ ] Build parser/serializer for `.widgets` with schema validation
- [ ] Implement code generation pipeline (UI structs, widget refs, event binding, layout init, resource loader)
- [ ] Implement project manager service (template init, dependency view, target switch)
- [ ] Integrate Rust Analyzer/LSP client service
- [ ] Implement build orchestration service (debug/release + incremental + log channels)

## P3 - Visual designer & editors

- [ ] Canvas model with selection/multi-select/group/lock/z-order
- [ ] Alignment/snap/distribution/grid helper system
- [ ] Property inspector data binding (layout/size/text/state/platform-native props)
- [ ] Signal-event visual binding editor and callback stub generation
- [ ] Bidirectional sync between code editor and designer model

## P4 - Debug, deploy, packaging

- [ ] Unified run/debug adapter interfaces
- [ ] Breakpoints/step/stack/watch protocol wiring
- [ ] Platform packaging adapters (EXE/MSI, APP/DMG, AppImage/deb, HAP)
- [ ] Harmony desktop deploy/sign/debug workflow (USB/remote)
- [ ] Release profile and artifact manifest generation

## P5 - UX polish & quality

- [ ] Apply product theme baseline with light-green primary token
- [ ] Accessibility, high-DPI, dark/light mode verification matrix
- [ ] Telemetry/logging and diagnostics panel
- [ ] Unit/integration/smoke test matrix by crate and platform
- [ ] CI workflow for lint/check/test/package dry-run

## 4) Engineering conventions

- Source code comments must be English only.
- Keep architecture docs and user-facing product docs bilingual if needed, but code comments remain English.
- All public APIs should include concise English Rustdoc.
- Keep changes minimal and layered; avoid mixing platform backend and IDE feature logic in the same commit.

## 5) Versioning policy (mandatory)

From now on, **every repo change must append one record** in this file under "Version Log".

Rules:

1. Start at `v1`, then increment as `v2`, `v3`, ...
2. One version entry can include multiple file edits from one logical change.
3. Entry format:
   - Version
   - Date (YYYY-MM-DD)
   - Summary
   - Changed files
   - Notes / risks
4. Do not rewrite historical entries; append only.

## 6) Version Log

### v1

- Date: 2026-03-01
- Summary: Initial review against target enterprise design and creation of actionable TODO roadmap.
- Changed files:
  - `todo.md` (new)
- Notes / risks:
  - Current codebase is a scaffold; large functional delta remains to reach the full native IDE target.
  - Future changes must append `v2+` entries in this section.

### v2

- Date: 2026-03-01
- Summary: Implemented v1 schema for `RustWidgets.toml` and `.widgets`, and integrated schema-aware project load/save with backward compatibility.
- Changed files:
  - `src/core/src/lib.rs`
  - `src/project/src/lib.rs`
  - `todo.md`
- Notes / risks:
  - `ProjectConfig` remains as a compatibility model; migration to a single canonical config model is still pending.
  - Typed error system is not introduced yet (still string-based errors in utility layer).

### v3

- Date: 2026-03-01
- Summary: Added GitHub upload baseline files, including MIT license, repository README, and improved ignore rules.
- Changed files:
  - `LICENSE` (new)
  - `README.md` (new)
  - `.gitignore`
  - `todo.md`
- Notes / risks:
  - `LICENSE` copyright holder uses `mikewolfli`; update if legal owner should differ.
  - Repository description and links can be refined once the public GitHub repo URL is finalized.
