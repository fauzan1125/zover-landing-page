use axum::{
    body::Body,
    http::{header, Response, StatusCode, Uri},
    response::{IntoResponse, Redirect},
    routing::get,
    Json, Router,
};
use rust_embed::RustEmbed;
use std::net::SocketAddr;
use std::path::Path;
use zover_landing::{get_latest_version, get_total_downloads, resolve_download_redirect};

#[derive(RustEmbed)]
#[folder = "public/"]
struct PublicAssets;

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3000);

    let app = Router::new()
        .route("/api/version", get(api_version))
        .route("/api/downloads", get(api_downloads))
        .route("/download", get(redirect_download))
        .fallback(static_handler);

    #[cfg(target_os = "windows")]
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    #[cfg(not(target_os = "windows"))]
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("ZoVer Landing Page berjalan di http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind landing server");
    axum::serve(listener, app).await.expect("serve landing");
}

async fn api_version() -> impl IntoResponse {
    let data = get_latest_version().await;
    let cache_ctrl = if data.release_available {
        "public, max-age=300, s-maxage=3600, stale-while-revalidate=86400"
    } else {
        "no-store"
    };
    (
        [(header::CACHE_CONTROL, cache_ctrl)],
        Json(data),
    )
}

async fn api_downloads() -> impl IntoResponse {
    let data = get_total_downloads().await;
    let cache_ctrl = if data.available {
        "public, max-age=300, s-maxage=3600, stale-while-revalidate=86400"
    } else {
        "no-store"
    };
    (
        [(header::CACHE_CONTROL, cache_ctrl)],
        Json(data),
    )
}

async fn redirect_download() -> impl IntoResponse {
    let (target, cache_ctrl) = match resolve_download_redirect().await {
        Some(url) => (url, "public, s-maxage=300, stale-while-revalidate=3600"),
        None => ("/?download=pending#download".to_string(), "no-store"),
    };
    (
        [(header::CACHE_CONTROL, cache_ctrl)],
        Redirect::temporary(&target),
    )
}

async fn static_handler(uri: Uri) -> impl IntoResponse {
    let mut rel = uri.path().trim_start_matches('/').to_string();
    if rel.is_empty() {
        rel = "index.html".to_string();
    }

    if rel.contains("..") || rel.contains('\\') || rel.starts_with('.') {
        return Response::builder()
            .status(StatusCode::FORBIDDEN)
            .body(Body::from("Forbidden"))
            .unwrap();
    }

    let cache_ctrl = if rel.starts_with("assets/") {
        "public, max-age=86400, s-maxage=86400"
    } else {
        "public, max-age=300, s-maxage=3600"
    };

    let disk_path = Path::new("public").join(&rel);
    if disk_path.is_file() {
        if let Ok(bytes) = std::fs::read(&disk_path) {
            let mime = mime_guess::from_path(&rel).first_or_octet_stream();
            return Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, mime.as_ref())
                .header(header::CACHE_CONTROL, cache_ctrl)
                .body(Body::from(bytes))
                .unwrap();
        }
    }

    if let Some(embedded) = PublicAssets::get(&rel) {
        let mime = mime_guess::from_path(&rel).first_or_octet_stream();
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, mime.as_ref())
            .header(header::CACHE_CONTROL, cache_ctrl)
            .body(Body::from(embedded.data))
            .unwrap();
    }

    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .body(Body::from("Not Found"))
        .unwrap()
}
