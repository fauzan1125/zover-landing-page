#[cfg(not(target_os = "windows"))]
use vercel_runtime::{run, service_fn, Error, Request, Response};
#[cfg(not(target_os = "windows"))]
use zover_landing::resolve_download_redirect;

#[cfg(not(target_os = "windows"))]
#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

#[cfg(not(target_os = "windows"))]
async fn handler(_req: Request) -> Result<Response<String>, Error> {
    let (target, cache_ctrl) = match resolve_download_redirect().await {
        Some(url) => (url, "public, s-maxage=300, stale-while-revalidate=3600"),
        None => ("/?download=pending#download".to_string(), "no-store"),
    };

    Ok(Response::builder()
        .status(302)
        .header("location", target)
        .header("cache-control", cache_ctrl)
        .body(String::new())?)
}

#[cfg(target_os = "windows")]
fn main() {
    println!("Gunakan `cargo run --bin zover-landing` untuk preview lokal Windows; api/download.rs berjalan di Vercel Linux.");
}
