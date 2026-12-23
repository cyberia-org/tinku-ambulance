# COCOMO II.2000 & COCOMO 81 Engineering Report — `Tinku Ambulance Service`

- **Repository:** https://github.com/cyberia-org/tinku-ambulance
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/tinku-ambulance/cocomo.html
- **Reference: [Google Maps listing](https://maps.app.goo.gl/eqKrH87BgX2fECUT9?g_st=ac).**************
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 3 | 184 | 7 | 2 | **175** |
| Rust (`crates/*`) | 4 | 195 | 22 | 5 | **168** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 66 | 15 | 0 | **51** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **403** |
| **All Tracked Text Total** | **17** | — | — | — | **475** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.403$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.403 | 0.92 | 140.5 | 2.43 | 0.38 | **$10,404** | **8,84,364** |
| Basic COCOMO 81 — Semi-Detached | 0.403 | 1.08 | 164.8 | 2.57 | 0.42 | **$12,204** | **10,37,319** |
| COCOMO II.2000 — Nominal | 0.403 | 1.08 | 164.5 | 3.76 | 0.29 | **$12,182** | **10,35,501** |
| COCOMO II.2000 — Classical Calibrated | 0.403 | 0.54 | 81.7 | 3.04 | 0.18 | **$6,048** | **5,14,049** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.403 | 0.25 | 38.3 | 2.46 | 0.10 | **$2,837** | **2,41,170** |

### B. All Tracked Text ($K = 0.475$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.475 | 1.10 | 166.9 | 2.59 | 0.42 | **$12,364** | **10,50,966** |
| Basic COCOMO 81 — Semi-Detached | 0.475 | 1.30 | 198.1 | 2.74 | 0.48 | **$14,671** | **12,47,003** |
| COCOMO II.2000 — Nominal | 0.475 | 1.30 | 197.1 | 3.99 | 0.33 | **$14,596** | **12,40,671** |
| COCOMO II.2000 — Classical Calibrated | 0.475 | 0.64 | 96.7 | 3.20 | 0.20 | **$7,158** | **6,08,444** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.475 | 0.30 | 44.9 | 2.58 | 0.11 | **$3,323** | **2,82,497** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **403 SLOC** (`10` files) | **475 SLOC** (`17` files) |
| **COCOMO II.2000 — Nominal** | **1.08 PM** · 3.76 mo · **$12,182** (`10,35,501 INR`) | 1.30 PM · 3.99 mo · **$14,596** (`12,40,671 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **0.54 PM** · 3.04 mo · **$6,048** (`5,14,049 INR`) | 0.64 PM · 3.20 mo · **$7,158** (`6,08,444 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.25 PM** · 2.46 mo · **$2,837** (`2,41,170 INR`) | 0.30 PM · 2.58 mo · **$3,323** (`2,82,497 INR`) |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **5** attributed AI session(s) and enriched via `gh` for `cyberia-org/tinku-ambulance`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/tinku-ambulance`](https://github.com/cyberia-org/tinku-ambulance) (Public, `37 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **5** |
| **Deduplicated Brain Data** | **0.28 MB** (`283.4 KB`) |
| **Raw Brain On-Disk Footprint** | 0.63 MB (`641.5 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **13,614** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.70 KB/SLOC` (`33.8 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `7.66x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$2,837** (`2,41,170 INR`, `0.25 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.33% share)** | **$1** (`98 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 108.8 KB | 0.11 MB | 38.4% |
| Steps, Tasks & Messages | 30.9 KB | 0.03 MB | 10.9% |
| Scratch Scripts (`scratch/`) | 65.6 KB | 0.06 MB | 23.1% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 78.1 KB | 0.08 MB | 27.6% |

<!-- END_BRAIN_DATA_ADDENDUM -->
