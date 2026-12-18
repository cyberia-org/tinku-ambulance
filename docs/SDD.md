# Software Design Document (SDD): Tinku Ambulance Service

## 1. Purpose and Scope
A single-page, mobile-first landing page for **Tinku ambulance service 24 hours**, located at MD Block Rd, West Bengal 713205 (Durgapur).

## 2. Data Sources
| Data | Source |
|---|---|
| Name, category (Ambulance service), address (MD Block Rd, West Bengal 713205), plus code (H89M+5P), rating (1.5, 2 reviews) | Google Maps listing |
| Transport checklist options | **Sample content**, because the listing has no structured service menu. Confirm availability directly. |

## 3. Architecture
```
web/ (HTML+CSS+JS) --imports--> web/pkg (wasm-bindgen) --calls--> ambulance-wasm --uses--> ambulance-core
```
- **ambulance-core**: pure Rust, zero dependencies. Holds listing constants, `SERVICES`, `by_category`, `checklist_count`, `services_json`, and 6 unit tests.
- **ambulance-wasm**: thin `#[wasm_bindgen]` wrappers (`services_json`, `checklist_count`, `address`, `plus_code`) with `wasm-opt = false` for `wasm-pack` compatibility.
- **web/**: static page. `app.js` loads WASM and falls back to an embedded JS array if WASM is not built locally.
- **CI/CD**: `ci.yml` validates formatting, clippy, unit tests, and `wasm32-unknown-unknown`; `pages.yml` builds WASM via `wasm-pack` and deploys `./web` to `gh-pages`.

## 4. UI Design
Sections: hero (24-hour badge, rating, Maps CTA), transport checklist (category tabs, add-to-checklist, selected count), about, location & emergency info (address, plus code, 108/102 national helplines, Google Maps button), and project docs.

## 5. Quality Attributes
Mobile-friendly, high-contrast dark emergency theme, accessible tab roles, zero third-party runtime dependencies.
