# SDLC: Tinku Ambulance Service

Model: Iterative Agile delivery within structured engineering phases.

| Phase | Activities | Output |
|---|---|---|
| Requirements | Extract Maps listing details, define Rust + WASM + GitHub Pages scope | [SDD](SDD.md) |
| Design | Core/WASM/web split, data sources, high-contrast emergency UI | [SDD](SDD.md), [GDD](GDD.md) |
| Implementation | `ambulance-core` with TDD, `ambulance-wasm` bindings, static `web/` | `crates/`, `web/` |
| Testing | `cargo fmt`, `cargo clippy`, `cargo test`, `wasm32` check, headless Chromium verification | CI results |
| Deployment | GitHub Actions `wasm-pack` build + publish to `gh-pages` | Live site |
| Maintenance | Confirm direct phone number and vehicle types with the service | [Agile Sprints](AGILE-SPRINTS.md) |
