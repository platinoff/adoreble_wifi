//! Topcoat UI shell (feature `topcoat-ui`, default on).
//!
//! Serves the existing `/ui` page through Topcoat while the axum API stays
//! mounted inside via `TowerRoute`, so every other route is unchanged.

use topcoat::{
    context::Cx,
    router::{
        Body, HeaderName, HeaderValue, Layer, LayerFuture, Next, Path, Router as TopcoatRouter,
        header, page, response::response_headers, tower::TowerRoute,
    },
    view::{NodeViewParts, PartsWriter, View, view},
};

const UI_HTML: &str = include_str!("../ui/static/index.html");

/// Defense-in-depth headers for `/ui`, the same policy the axum `ui_page`
/// handler sets: the page keeps its API token in localStorage, so it must
/// never be cached and must carry a strict CSP.
const UI_CSP: &str = "default-src 'self'; connect-src 'self'; script-src 'self' 'unsafe-inline'; \
     style-src 'self' 'unsafe-inline'; img-src 'self' data:; frame-ancestors 'none'; \
     base-uri 'none'";

/// Queues the `/ui` security headers on the final response (errors included).
struct UiSecurityHeaders;

impl Layer for UiSecurityHeaders {
    fn path(&self) -> Option<&Path> {
        Some(Path::new("/ui"))
    }

    fn handle<'a>(&'a self, cx: &'a Cx, body: Body, next: Next<'a>) -> LayerFuture<'a> {
        Box::pin(async move {
            let headers = response_headers(cx);
            headers.append(
                header::CACHE_CONTROL,
                HeaderValue::from_static("no-store, max-age=0"),
            );
            headers.append(
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            );
            headers.append(
                HeaderName::from_static("content-security-policy"),
                HeaderValue::from_static(UI_CSP),
            );
            next.run(cx, body).await
        })
    }
}

/// Trusted raw HTML node: renders repo-owned markup verbatim.
/// Never pass user input through this (XSS).
struct RawHtml(String);

impl NodeViewParts for RawHtml {
    fn into_view_parts(self, _cx: &Cx, parts: &mut PartsWriter<'_>) {
        parts.push_str_unescaped(&self.0);
    }
}

/// Splits the UI document into `<head>` inner and `<body>` inner content.
fn split_doc(html: &str) -> (&str, &str) {
    let head_open = html.find("<head>").map(|i| i + "<head>".len()).unwrap_or(0);
    let head_close = html.find("</head>").unwrap_or(html.len());
    let body_open = html
        .find("<body")
        .and_then(|i| html[i..].find('>').map(|j| i + j + 1))
        .unwrap_or(html.len());
    let body_close = html.find("</body>").unwrap_or(html.len());
    (&html[head_open..head_close], &html[body_open..body_close])
}

#[page("/ui")]
async fn ui(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let (head, body) = split_doc(UI_HTML);
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>(RawHtml(head.to_string()))</head>
            <body>(RawHtml(body.to_string()))</body>
        </html>
    })
}

/// Topcoat outer router with the existing axum app mounted inside.
pub fn topcoat_router(state: crate::AppState) -> TopcoatRouter {
    TopcoatRouter::builder()
        .page(ui)
        .layer(UiSecurityHeaders)
        .route(TowerRoute::any("/{*rest}", crate::router(state)))
        .build()
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::atomic::AtomicU64;
    use std::sync::{Arc, Mutex};

    use axum::body::Body as AxumBody;
    use axum::http::Request as AxumRequest;
    use topcoat::router::{HeaderMap, request::Request as TopcoatRequest, to_bytes};
    use tower::ServiceExt;

    use super::*;

    fn test_state() -> crate::AppState {
        // Scratch stays inside the workspace (`target/`), never Windows temp.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-tmp/topcoat-ui");
        let _ = std::fs::create_dir_all(&dir);
        crate::AppState {
            settings: Arc::new(Mutex::new(adoreble_core::Settings::default())),
            token: Arc::new("test-token".to_string()),
            data_dir: dir,
            log_ring: Arc::new(Mutex::new(VecDeque::new())),
            log_seq: Arc::new(AtomicU64::new(0)),
        }
    }

    async fn axum_ui() -> (u16, String) {
        let app = crate::router(test_state());
        let resp = app
            .oneshot(
                AxumRequest::builder()
                    .uri("/ui")
                    .body(AxumBody::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = resp.status().as_u16();
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    async fn topcoat_get(uri: &str) -> (u16, HeaderMap, String) {
        let router = topcoat_router(test_state());
        let resp = router
            .handle(
                TopcoatRequest::builder()
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
        let status = resp.status().as_u16();
        let headers = resp.headers().clone();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        (
            status,
            headers,
            String::from_utf8_lossy(&bytes).into_owned(),
        )
    }

    fn inner<'a>(html: &'a str, open: &str, close: &str) -> &'a str {
        let start = html.find(open).map(|i| i + open.len()).unwrap_or(0);
        let end = html.find(close).unwrap_or(html.len());
        &html[start..end]
    }

    #[tokio::test]
    async fn topcoat_ui_renders_the_same_page_as_axum() {
        let (ax_status, ax_body) = axum_ui().await;
        let (tc_status, _, tc_body) = topcoat_get("/ui").await;
        assert_eq!(ax_status, 200);
        assert_eq!(tc_status, 200);
        assert_eq!(
            inner(&tc_body, "<head>", "</head>"),
            inner(&ax_body, "<head>", "</head>"),
            "head content must match the axum page"
        );
        assert_eq!(
            inner(&tc_body, "<body>", "</body>"),
            inner(&ax_body, "<body>", "</body>"),
            "body content must match the axum page"
        );
        assert!(tc_body.contains("Adoreble Wi-Fi"));
        assert!(tc_body.contains("127.0.0.1:9770"));
    }

    #[tokio::test]
    async fn topcoat_ui_keeps_the_axum_security_headers() {
        let (status, headers, _) = topcoat_get("/ui").await;
        assert_eq!(status, 200);
        let value = |name: &str| {
            headers
                .get(name)
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
        };
        assert!(value("cache-control").contains("no-store"));
        assert_eq!(value("x-content-type-options"), "nosniff");
        let csp = value("content-security-policy");
        assert!(csp.contains("default-src 'self'"), "CSP missing: {csp}");
        assert!(csp.contains("frame-ancestors 'none'"), "CSP weak: {csp}");
    }

    #[tokio::test]
    async fn topcoat_outer_router_passes_api_routes_to_axum() {
        let (status, _, body) = topcoat_get("/health").await;
        assert_eq!(status, 200);
        assert!(body.contains("\"ok\""), "health body: {body}");
    }
}
