#[cfg(not(target_os = "windows"))]
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};
#[cfg(not(target_os = "windows"))]
use zover_landing::get_total_downloads;

#[cfg(not(target_os = "windows"))]
#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

#[cfg(not(target_os = "windows"))]
async fn handler(_req: Request) -> Result<Response<ResponseBody>, Error> {
    let data = get_total_downloads().await;
    let body = serde_json::to_string(&data).unwrap_or_else(|_| "{}".to_string());

    let res = Response::builder()
        .status(200)
        .header("Content-Type", "application/json; charset=utf-8")
        .header("Cache-Control", "public, s-maxage=3600, stale-while-revalidate=86400")
        .body(ResponseBody::from(body))?;

    Ok(res)
}

#[cfg(target_os = "windows")]
fn main() {
    println!("Gunakan `cargo run --bin zover-landing` untuk preview lokal Windows; api/downloads.rs berjalan di Vercel Linux.");
}
