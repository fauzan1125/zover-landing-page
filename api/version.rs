#[cfg(not(target_os = "windows"))]
use vercel_runtime::{run, service_fn, Error, Request, Response};
#[cfg(not(target_os = "windows"))]
use zover_landing::get_latest_version;

#[cfg(not(target_os = "windows"))]
#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

#[cfg(not(target_os = "windows"))]
async fn handler(_req: Request) -> Result<Response<String>, Error> {
    let data = get_latest_version().await;
    let cache_ctrl = if data.release_available {
        "public, max-age=300, s-maxage=3600, stale-while-revalidate=86400"
    } else {
        "no-store"
    };
    let body = serde_json::to_string(&data).unwrap_or_else(|_| "{}".to_string());

    Ok(Response::builder()
        .status(200)
        .header("content-type", "application/json; charset=utf-8")
        .header("cache-control", cache_ctrl)
        .body(body)?)
}

#[cfg(target_os = "windows")]
fn main() {
    println!("Gunakan `cargo run --bin zover-landing` untuk preview lokal Windows; api/version.rs berjalan di Vercel Linux.");
}
