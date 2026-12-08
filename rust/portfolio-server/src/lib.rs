mod assets;
mod html;
mod icons;

use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, HeaderName, HeaderValue, Request, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use portfolio_core::{
    robots_txt, sitemap_xml, validate_contact_form, ContactFormInput, DEFAULT_GA_ID,
    DEFAULT_GOOGLE_VERIFICATION, DEFAULT_GTM_ID, DEFAULT_SITE_URL, SECURITY_HEADERS,
};
use serde::Serialize;
use serde_json::json;
use std::sync::Arc;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use tower_http::compression::CompressionLayer;

#[derive(Clone)]
pub struct AppState {
    pub site_url: String,
    pub gtm_id: String,
    pub ga_id: String,
    pub google_verification: String,
    pub emailjs_service_id: Option<String>,
    pub emailjs_template_id: Option<String>,
    pub emailjs_public_key: Option<String>,
    pub http_client: reqwest::Client,
}

impl AppState {
    pub fn from_env() -> Self {
        Self {
            site_url: std::env::var("NEXT_PUBLIC_SITE_URL")
                .unwrap_or_else(|_| DEFAULT_SITE_URL.to_string()),
            gtm_id: std::env::var("NEXT_PUBLIC_GTM_ID")
                .unwrap_or_else(|_| DEFAULT_GTM_ID.to_string()),
            ga_id: std::env::var("NEXT_PUBLIC_GA_ID").unwrap_or_else(|_| DEFAULT_GA_ID.to_string()),
            google_verification: std::env::var("NEXT_PUBLIC_GOOGLE_SITE_VERIFICATION")
                .unwrap_or_else(|_| DEFAULT_GOOGLE_VERIFICATION.to_string()),
            emailjs_service_id: std::env::var("NEXT_PUBLIC_EMAILJS_SERVICE_ID")
                .ok()
                .filter(|v| !v.is_empty()),
            emailjs_template_id: std::env::var("NEXT_PUBLIC_EMAILJS_TEMPLATE_ID")
                .ok()
                .filter(|v| !v.is_empty()),
            emailjs_public_key: std::env::var("NEXT_PUBLIC_EMAILJS_PUBLIC_KEY")
                .ok()
                .filter(|v| !v.is_empty()),
            http_client: reqwest::Client::new(),
        }
    }
}

#[derive(Serialize)]
struct ContactApiResponse {
    ok: bool,
    message: String,
}

fn now_iso() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .expect("current UTC timestamp is RFC 3339 compatible")
}

struct HomeTemplate {
    prefix: Box<str>,
    suffix: Box<str>,
}

impl HomeTemplate {
    fn new(state: &AppState) -> Self {
        const MARKER: &str = "__PORTFOLIO_MODIFIED_TIMESTAMP__";
        let cfg = html::RenderConfig {
            site_url: &state.site_url,
            gtm_id: &state.gtm_id,
            ga_id: &state.ga_id,
            google_verification: &state.google_verification,
            emailjs_service_id: state.emailjs_service_id.as_deref(),
            emailjs_template_id: state.emailjs_template_id.as_deref(),
            emailjs_public_key: state.emailjs_public_key.as_deref(),
            date_modified_iso: MARKER,
        };
        let rendered = html::render_portfolio_page(&cfg);
        let field = format!("\"dateModified\":\"{MARKER}\"");
        let start = rendered
            .find(&field)
            .expect("profile schema contains dateModified")
            + "\"dateModified\":\"".len();
        let end = start + MARKER.len();
        Self {
            prefix: rendered[..start].into(),
            suffix: rendered[end..].into(),
        }
    }

    fn render(&self, timestamp: &str) -> String {
        let mut page =
            String::with_capacity(self.prefix.len() + timestamp.len() + self.suffix.len());
        page.push_str(&self.prefix);
        page.push_str(timestamp);
        page.push_str(&self.suffix);
        page
    }
}

pub fn app_router(state: Arc<AppState>) -> Router {
    let home = Arc::new(HomeTemplate::new(&state));
    Router::new()
        .route(
            "/",
            get(move || {
                let home = Arc::clone(&home);
                async move { Html(home.render(&now_iso())) }
            }),
        )
        .route("/robots.txt", get(robots_handler))
        .route("/sitemap.xml", get(sitemap_handler))
        .route("/llms.txt", get(llms_handler))
        .route("/styles.css", get(styles_handler))
        .route("/favicon.avif", get(favicon_handler))
        .route("/og-image.avif", get(og_image_handler))
        .route("/profile-picture.avif", get(profile_picture_handler))
        .route("/assets/{name}", get(asset_handler))
        .route("/pkg/{name}", get(wasm_pkg_handler))
        .route("/api/contact", post(contact_handler))
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(apply_security_headers))
        .with_state(state)
}

async fn apply_security_headers(req: Request<Body>, next: Next) -> Response {
    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    for (k, v) in SECURITY_HEADERS {
        if let (Ok(name), Ok(val)) = (
            HeaderName::from_bytes(k.as_bytes()),
            HeaderValue::from_str(v),
        ) {
            headers.insert(name, val);
        }
    }
    res
}

async fn profile_picture_handler() -> Response {
    asset_handler(Path("profile-picture.avif".into())).await
}

async fn robots_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        robots_txt(&state.site_url),
    )
}

async fn sitemap_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let now_iso = now_iso();
    (
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        sitemap_xml(&state.site_url, &now_iso),
    )
}

async fn llms_handler() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        assets::LLMS_TXT,
    )
}

async fn styles_handler() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        assets::STYLES_CSS,
    )
}

async fn favicon_handler() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/avif"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        assets::FAVICON_AVIF,
    )
}

async fn og_image_handler() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/avif"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        assets::OG_IMAGE_AVIF,
    )
}

async fn asset_handler(Path(name): Path<String>) -> Response {
    let asset = assets::lookup_image_asset(&name)
        .map(|bytes| (bytes, "image/avif"))
        .or_else(|| {
            assets::FONT_ASSETS
                .iter()
                .find(|(font, _)| *font == name)
                .map(|(_, bytes)| (*bytes, "font/woff2"))
        });
    match asset {
        Some((bytes, content_type)) => (
            [
                (header::CONTENT_TYPE, content_type),
                (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
            ],
            bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn wasm_pkg_handler(Path(name): Path<String>) -> Response {
    match name.as_str() {
        "portfolio_wasm.js" => (
            [(
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            )],
            assets::WASM_JS,
        )
            .into_response(),
        "portfolio_wasm_bg.wasm" => (
            [(header::CONTENT_TYPE, "application/wasm")],
            assets::WASM_BG,
        )
            .into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn contact_handler(
    State(state): State<Arc<AppState>>,
    Json(input): Json<ContactFormInput>,
) -> (StatusCode, Json<ContactApiResponse>) {
    if let Err(err) = validate_contact_form(&input) {
        return (
            StatusCode::BAD_REQUEST,
            Json(ContactApiResponse {
                ok: false,
                message: err.to_string(),
            }),
        );
    }

    let (Some(service_id), Some(template_id), Some(public_key)) = (
        state.emailjs_service_id.as_deref(),
        state.emailjs_template_id.as_deref(),
        state.emailjs_public_key.as_deref(),
    ) else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ContactApiResponse {
                ok: false,
                message: "Email service is not configured on this server.".into(),
            }),
        );
    };

    let body = json!({
        "service_id": service_id,
        "template_id": template_id,
        "user_id": public_key,
        "template_params": {
            "name": input.name,
            "email": input.email,
            "title": input.subject,
            "message": format!(
                "Name: {}\nEmail: {}\nSubject: {}\n\nMessage:\n{}",
                input.name, input.email, input.subject, input.message
            ),
            "time": now_iso(),
        }
    });

    match state
        .http_client
        .post("https://api.emailjs.com/api/v1.0/email/send")
        .json(&body)
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => (
            StatusCode::OK,
            Json(ContactApiResponse {
                ok: true,
                message: "Message sent successfully!".into(),
            }),
        ),
        _ => (
            StatusCode::BAD_GATEWAY,
            Json(ContactApiResponse {
                ok: false,
                message: "Failed to send message. Please try again later.".into(),
            }),
        ),
    }
}

/// Exports a Vercel Build Output API v3 directory (`.vercel/output`) containing static Rust SSR + WASM assets.
pub fn export_vercel_output(state: &AppState, out_dir: &std::path::Path) -> std::io::Result<()> {
    use std::fs;

    let static_dir = out_dir.join("static");
    let assets_dir = static_dir.join("assets");
    let pkg_dir = static_dir.join("pkg");
    fs::create_dir_all(&assets_dir)?;
    fs::create_dir_all(&pkg_dir)?;

    let now_iso = now_iso();
    let cfg = html::RenderConfig {
        site_url: &state.site_url,
        gtm_id: &state.gtm_id,
        ga_id: &state.ga_id,
        google_verification: &state.google_verification,
        emailjs_service_id: state.emailjs_service_id.as_deref(),
        emailjs_template_id: state.emailjs_template_id.as_deref(),
        emailjs_public_key: state.emailjs_public_key.as_deref(),
        date_modified_iso: &now_iso,
    };

    fs::write(
        static_dir.join("index.html"),
        html::render_portfolio_page(&cfg),
    )?;
    fs::write(static_dir.join("styles.css"), assets::STYLES_CSS)?;
    fs::write(static_dir.join("robots.txt"), robots_txt(&state.site_url))?;
    fs::write(
        static_dir.join("sitemap.xml"),
        sitemap_xml(&state.site_url, &now_iso),
    )?;
    fs::write(static_dir.join("llms.txt"), assets::LLMS_TXT)?;
    fs::write(static_dir.join("favicon.avif"), assets::FAVICON_AVIF)?;
    fs::write(static_dir.join("og-image.avif"), assets::OG_IMAGE_AVIF)?;
    if let Some(profile_bytes) = assets::lookup_image_asset("profile-picture.avif") {
        fs::write(static_dir.join("profile-picture.avif"), profile_bytes)?;
    }

    for (name, bytes) in assets::IMAGE_ASSETS.iter().chain(assets::FONT_ASSETS) {
        fs::write(assets_dir.join(name), bytes)?;
    }
    fs::write(pkg_dir.join("portfolio_wasm.js"), assets::WASM_JS)?;
    fs::write(pkg_dir.join("portfolio_wasm_bg.wasm"), assets::WASM_BG)?;

    let mut sec_headers = serde_json::Map::new();
    for (k, v) in SECURITY_HEADERS {
        sec_headers.insert(
            (*k).to_string(),
            serde_json::Value::String((*v).to_string()),
        );
    }
    let config = json!({
        "version": 3,
        "routes": [
            {
                "src": "/(.*)",
                "headers": sec_headers,
                "continue": true
            },
            {
                "src": "/assets/(.*)",
                "headers": { "cache-control": "public, max-age=31536000, immutable" },
                "continue": true
            },
            {
                "src": "/pkg/(.*)\\.wasm$",
                "headers": { "content-type": "application/wasm", "cache-control": "public, max-age=3600" },
                "continue": true
            },
            { "handle": "filesystem" }
        ]
    });
    fs::write(
        out_dir.join("config.json"),
        serde_json::to_string_pretty(&config)?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn test_app() -> Router {
        app_router(Arc::new(AppState::from_env()))
    }

    #[test]
    fn cached_home_matches_fresh_render_for_each_timestamp() {
        let state = AppState::from_env();
        let cached = HomeTemplate::new(&state);
        for timestamp in ["2026-01-02T03:04:05+00:00", "2031-12-31T23:59:59+00:00"] {
            let cfg = html::RenderConfig {
                site_url: &state.site_url,
                gtm_id: &state.gtm_id,
                ga_id: &state.ga_id,
                google_verification: &state.google_verification,
                emailjs_service_id: state.emailjs_service_id.as_deref(),
                emailjs_template_id: state.emailjs_template_id.as_deref(),
                emailjs_public_key: state.emailjs_public_key.as_deref(),
                date_modified_iso: timestamp,
            };
            assert_eq!(cached.render(timestamp), html::render_portfolio_page(&cfg));
        }
    }

    #[tokio::test]
    async fn home_page_renders_all_sections_and_security_headers() {
        let res = test_app()
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.headers().get("x-frame-options").unwrap(), "SAMEORIGIN");
        assert_eq!(
            res.headers().get("x-content-type-options").unwrap(),
            "nosniff"
        );

        let body = res.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8(body.to_vec()).unwrap();
        assert!(text.contains("DARSHAN GOWDA G S"));
        assert!(text.contains("MeetMaxxing"));
        assert!(text.contains("AWS Academy Graduate"));
        assert!(text.contains("/pkg/portfolio_wasm.js"));
    }

    #[tokio::test]
    async fn crawl_and_asset_routes_respond_ok() {
        for uri in [
            "/robots.txt",
            "/sitemap.xml",
            "/llms.txt",
            "/styles.css",
            "/favicon.avif",
            "/og-image.avif",
            "/profile-picture.avif",
            "/assets/profile-picture.avif",
            "/assets/profile-560.avif",
            "/assets/profile-800.avif",
            "/pkg/portfolio_wasm.js",
            "/pkg/portfolio_wasm_bg.wasm",
        ] {
            let res = test_app()
                .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK, "route failed: {uri}");
        }
    }

    #[tokio::test]
    async fn every_local_font_is_served_with_woff2_content_type() {
        for (name, bytes) in assets::FONT_ASSETS {
            assert!(assets::FONTS_CSS.contains(&format!("/assets/{name}")));
            let res = test_app()
                .oneshot(
                    Request::builder()
                        .uri(format!("/assets/{name}"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            assert_eq!(res.headers()[header::CONTENT_TYPE], "font/woff2");
            assert_eq!(
                res.into_body().collect().await.unwrap().to_bytes().as_ref(),
                *bytes
            );
        }
    }

    #[tokio::test]
    async fn contact_endpoint_rejects_invalid_payload() {
        let req = Request::builder()
            .method("POST")
            .uri("/api/contact")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"name":"","email":"bad","subject":"hi","message":"short"}"#,
            ))
            .unwrap();
        let res = test_app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn exports_complete_vercel_prebuilt_bundle() {
        let dir =
            std::env::temp_dir().join(format!("rust-portfolio-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        export_vercel_output(&AppState::from_env(), &dir).unwrap();
        assert!(dir.join("config.json").is_file());
        assert!(dir.join("static/index.html").is_file());
        assert!(dir.join("static/styles.css").is_file());
        assert!(dir.join("static/pkg/portfolio_wasm_bg.wasm").is_file());
        for (name, _) in assets::FONT_ASSETS {
            assert!(dir.join("static/assets").join(name).is_file());
        }
        assert!(dir.join("static/profile-picture.avif").is_file());
        assert!(dir
            .join("static/assets/MeetMaxxing-thumbnail.avif")
            .is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
