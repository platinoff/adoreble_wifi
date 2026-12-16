//! Topcoat UI shell (feature `topcoat-ui`, default off).
//!
//! Serves the existing `/ui` page through Topcoat while the axum API stays
//! mounted inside via `TowerRoute`, so every other route is unchanged.

use std::future::Future;

use topcoat::{
    context::Cx,
    router::{Router as TopcoatRouter, page, tower::TowerRoute},
    view::{NodeViewParts, PartsWriter, View, view},
};

const UI_HTML: &str = include_str!("../ui/static/index.html");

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
        .route(TowerRoute::any("/{*rest}", crate::router(state)))
        .build()
}
