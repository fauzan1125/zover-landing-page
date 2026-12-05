# ZoVer Landing Page (Rust + Vercel)

Halaman arahan resmi untuk **ZoVer (Zone Overlay)** dengan arsitektur **100% Rust**:
- **Produksi (Vercel):** 3 fungsi serverless Rust berbasis `vercel_runtime = "2"` di `api/` (`version.rs`, `downloads.rs`, `download.rs`) + file statis di `public/`.
- **Preview lokal (Windows):** server Axum + `rust-embed` di `src/bin/zover_landing.rs` (`cargo run --bin zover-landing`).

## Struktur

```text
zover-landing-page/
├── Cargo.toml
├── Cargo.lock
├── vercel.json
├── api/
│   ├── version.rs      # GET /api/version (proxy GitHub Release & web fallback)
│   ├── downloads.rs    # GET /api/downloads (total download_count seluruh release)
│   └── download.rs     # GET /download (302 redirect ke asset .exe terbaru)
├── src/
│   ├── lib.rs          # Logika GitHub Releases API, web fallback, cache 1 jam, & unit test
│   └── bin/
│       └── zover_landing.rs  # Server Axum lokal untuk preview & pengujian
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
