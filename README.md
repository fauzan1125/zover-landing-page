# ZoVer Landing Page (Rust + Vercel)

Halaman arahan resmi untuk **ZoVer (Zone Overlay)** dengan arsitektur **100% Rust Standalone Axum Server**:
- **Produksi (Vercel):** 1 server Axum mandiri di `src/main.rs` (Application Preset: **Rust**) yang menyematkan aset statis `public/` via `rust-embed` dan melayani seluruh route (`/`, `/api/version`, `/api/downloads`, `/download`, dan file statis).
- **Preview lokal (Windows):** binary yang sama dijalankan langsung lewat `cargo run --bin zover-landing`.

## Struktur

```text
zover-landing-page/
├── Cargo.toml
├── Cargo.lock
├── vercel.json
├── src/
│   ├── lib.rs          # Logika GitHub Releases API, cache in-memory 1 jam, & unit test
│   └── main.rs         # Standalone Axum server + rust-embed untuk Vercel & lokal
└── public/
    ├── index.html
    ├── styles.css
    ├── app.js
    ├── i18n/
    │   ├── id.json
    │   └── en.json
    └── assets/
        ├── zover-logo-light.png
        ├── zover-logo-dark.png
        └── favicon.png
```

## Menjalankan Lokal (Windows)

```powershell
$env:CARGO_TARGET_DIR = "D:\zover-landing-target"
$env:TEMP = "D:\zover-temp"
$env:TMP = "D:\zover-temp"
cargo run --bin zover-landing
```

Buka `http://127.0.0.1:3000`.

## Menjalankan Unit Test

```powershell
$env:CARGO_TARGET_DIR = "D:\zover-landing-target"
$env:TEMP = "D:\zover-temp"
$env:TMP = "D:\zover-temp"
cargo test --lib
```
