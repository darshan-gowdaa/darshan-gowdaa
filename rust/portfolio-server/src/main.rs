use portfolio_server::{app_router, export_vercel_output, AppState};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let _ = dotenvy::from_filename(".env.local");
    let _ = dotenvy::dotenv();

    let mut args = std::env::args().skip(1);
    if let Some(arg) = args.next() {
        if arg == "--export-vercel" {
            let out_dir = args
                .next()
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(".vercel/output"));
            let state = AppState::from_env();
            export_vercel_output(&state, &out_dir).expect("failed to export Vercel output");
            println!("Exported Vercel Build Output to {}", out_dir.display());
            return;
        }
    }

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3000);
    let addr = format!("0.0.0.0:{port}");

    let state = Arc::new(AppState::from_env());
    let router = app_router(state);

    let listener = TcpListener::bind(&addr)
        .await
        .expect("failed to bind TCP listener");
    println!("Rust portfolio server listening on http://127.0.0.1:{port}");
    axum::serve(listener, router)
        .await
        .expect("server exited unexpectedly");
}
