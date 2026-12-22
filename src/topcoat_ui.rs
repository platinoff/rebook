//! Topcoat UI (feature `topcoat-ui`, default off).
//!
//! Migrated pages: `/products`, `/kdp`, `/cover`, `/view3d`, `/studio` - the
//! static HTML documents of [`crate::web`]. Topcoat owns those pages; the
//! existing axum app stays mounted inside via `TowerRoute` for every other
//! route (`/health`, APIs, the viewer fallback). Each page re-emits the legacy
//! document split into `<head>`/`<body>`, so the markup is identical by
//! construction (the parity test below pins it).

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

/// Re-emits one legacy document as a Topcoat view (owned data only).
fn document<'a>(cx: &'a Cx, html: String) -> impl View + 'a {
    let lang = html_lang(&html).to_string();
    let (head, body) = split_doc(&html);
    let (head, body) = (head.to_string(), body.to_string());
    view! {
        <!DOCTYPE html>
        <html lang=(lang)>
            <head>(RawHtml(head))</head>
            <body>(RawHtml(body))</body>
        </html>
    }
}

macro_rules! legacy_page {
    ($name:ident, $path:literal, $render:path) => {
        #[page($path)]
        async fn $name(cx: &Cx) -> topcoat::Result<impl View + '_> {
            Ok(document(cx, $render()))
        }
    };
}

legacy_page!(products, "/products", crate::web::products_html);
legacy_page!(kdp, "/kdp", crate::web::kdp_html);
legacy_page!(cover, "/cover", crate::web::cover_html);
legacy_page!(view3d, "/view3d", crate::web::view3d_html);
legacy_page!(studio, "/studio", crate::web::studio_html);

/// Topcoat outer router with the existing axum app mounted inside.
pub fn topcoat_router(app: axum::Router) -> TopcoatRouter {
    let root = app.clone();
    TopcoatRouter::builder()
        .page(products)
        .page(kdp)
        .page(cover)
        .page(view3d)
        .page(studio)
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
            .join("topcoat-pages");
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
    async fn topcoat_pages_carry_the_legacy_documents() {
        let pages = [
            ("/products", crate::web::products_html()),
            ("/kdp", crate::web::kdp_html()),
            ("/cover", crate::web::cover_html()),
            ("/view3d", crate::web::view3d_html()),
            ("/studio", crate::web::studio_html()),
        ];
        for (path, legacy) in pages {
            let (head, body) = split_doc(&legacy);
            assert!(!head.is_empty(), "{path} head split");
            assert!(!body.is_empty(), "{path} body split");
            let (status, served) = get(path).await;
            assert_eq!(status, 200, "{path}");
            assert!(served.contains(head), "{path}: head inner content verbatim");
            assert!(served.contains(body), "{path}: body inner content verbatim");
            assert!(served.starts_with("<!DOCTYPE html>"), "{path}");
        }
    }

    #[tokio::test]
    async fn axum_app_stays_mounted_for_health() {
        let (status, served) = get("/health").await;
        assert_eq!(status, 200);
        assert_eq!(served, "ok");
    }

    #[tokio::test]
    async fn api_routes_pass_through_the_mount() {
        use http_body_util::BodyExt;
        use tower::ServiceExt;
        let legacy = test_app()
            .oneshot(
                axum::http::Request::builder()
                    .uri("/api/books")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let legacy_status = legacy.status().as_u16();
        let legacy_body = legacy.into_body().collect().await.unwrap().to_bytes();
        let (status, served) = get("/api/books").await;
        assert_eq!(status, legacy_status);
        assert_eq!(served.as_bytes(), &legacy_body[..]);
    }
}
