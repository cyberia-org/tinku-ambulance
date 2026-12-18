# Tinku Ambulance Service

Landing page for **Tinku ambulance service 24 hours** – MD Block Rd, West Bengal 713205 (Durgapur).
[Google Maps](https://maps.app.goo.gl/eqKrH87BgX2fECUT9?g_st=ac)

Stack: Rust workspace (`ambulance-core` logic + tests, `ambulance-wasm` bindings) + static `web/`, deployed to `gh-pages` by GitHub Actions.

> Name, category, address, plus code, and rating come from the Google Maps listing. Transport checklist items are **sample content** – confirm vehicle availability and charges directly.

```bash
cargo test --workspace
wasm-pack build crates/ambulance-wasm --release --target web --out-dir ../../web/pkg
python3 -m http.server -d web
```

Docs: [SDD](docs/SDD.md) · [GDD](docs/GDD.md) · [SDLC](docs/SDLC.md) · [Agile Sprints](docs/AGILE-SPRINTS.md) · [COCOMO II](docs/COCOMO-2000-REPORT.md)
