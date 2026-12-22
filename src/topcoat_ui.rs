//! Topcoat UI pilot (feature `topcoat-ui`, default off).
//!
//! First migrated page: `/products` (static HTML from [`crate::web::products_html`]).
//! Topcoat owns that page; the existing axum app stays mounted inside via
//! `TowerRoute` for every other route (`/health`, APIs, the viewer fallback).
//! The page re-emits the legacy document split into `<head>`/`<body>`, so the
//! markup is identical by construction (the parity test below pins it).

use std::future::Future;

use topcoat::{
    context::Cx,
    router::{Router as TopcoatRouter, page, tower::TowerRoute},
    view::{NodeViewParts, PartsWriter, View, view},
};

/// Trusted raw HTML node: renders repo-owned markup verbatim.
/// Never pass user input through this (XSS).
struct RawHtml(String);

impl NodeViewParts for RawHtml {
    fn into_view_parts(self, _cx: &Cx, parts: &mut PartsWriter<'_>) {
        parts.push_str_unescaped(&self.0);
    }
}

/// Splits the legacy document into `<head>` inner and `<body>` inner content.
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

/// The `lang` the legacy document declares, kept on the rebuilt document.
fn html_lang(html: &str) -> &str {
    html.split_once("<html lang=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(lang, _)| lang)
        .unwrap_or("uk")
}

#[page("/products")]
async fn products(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let html = crate::web::products_html();
    let lang = html_lang(&html).to_string();
    let (head, body) = split_doc(&html);
    let (head, body) = (head.to_string(), body.to_string());
    Ok(view! {
        <!DOCTYPE html>
        <html lang=(lang)>
            <head>(RawHtml(head))</head>
            <body>(RawHtml(body))</body>
        </html>
    })
}

/// Topcoat outer router with the existing axum app mounted inside.
pub fn topcoat_router(app: axum::Router) -> TopcoatRouter {
    let root = app.clone();
    TopcoatRouter::builder()
        .page(products)
        .route(TowerRoute::any("/{*rest}", app))
        .route(TowerRoute::any("/", root))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::web::AppState;
    use std::sync::Arc;

    fn test_app() -> axum::Router {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("topcoat-pilot");
        crate::web::router(Arc::new(AppState {
            books: Vec::new(),
            root: root.clone(),
            drafts_root: root.join("drafts"),
            products_root: root.join("products"),
        }))
    }

    async fn get(path: &str) -> (u16, String) {
        let router = topcoat_router(test_app());
        let request = topcoat::router::request::Request::builder()
            .uri(path)
            .body(topcoat::router::Body::empty())
            .unwrap();
        let response = router.handle(request).await;
        let status = response.status().as_u16();
        let bytes = topcoat::router::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn topcoat_products_carries_the_legacy_document() {
        let legacy = crate::web::products_html();
        let (head, body) = split_doc(&legacy);
        let (status, served) = get("/products").await;
        assert_eq!(status, 200);
        assert!(served.contains(head), "head inner content must be verbatim");
        assert!(served.contains(body), "body inner content must be verbatim");
        assert!(served.starts_with("<!DOCTYPE html>"));
    }

    #[tokio::test]
    async fn axum_app_stays_mounted_for_health() {
        let (status, served) = get("/health").await;
        assert_eq!(status, 200);
        assert_eq!(served, "ok");
    }
}
