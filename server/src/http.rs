//! Serves a [`Site`] over HTTP.

use crate::{
    extras,
    site::{Asset, Site},
};
use axum::{
    Router,
    extract::{Request, State},
    http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer, services::ServeDir, set_header::SetResponseHeaderLayer,
    trace::TraceLayer,
};

/// How long a client may use a file before asking whether it changed.
const CACHE_CONTROL: &str = "public, max-age=300";
/// The pages need only their own files. The live examples also size their
/// canvas with a style attribute, and load fonts for scripts that the one they
/// have lacks.
const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; \
     connect-src 'self' https://cdn.jsdelivr.net; style-src 'self'; \
     style-src-attr 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; \
     frame-src 'self'; base-uri 'none'; frame-ancestors 'self'";

/// A service with every file of `site`, and `/healthz` for load balancers.
pub fn router(site: Site) -> Router {
    let mut router = Router::new().route("/healthz", get(|| async { "ok" }));
    for directory in [extras::ICONS, extras::DEMO] {
        let files = ServiceBuilder::new()
            .layer(SetResponseHeaderLayer::overriding(
                header::CACHE_CONTROL,
                HeaderValue::from_static(CACHE_CONTROL),
            ))
            .layer(SetResponseHeaderLayer::overriding(
                header::ACCESS_CONTROL_ALLOW_ORIGIN,
                HeaderValue::from_static("*"),
            ))
            .layer(SetResponseHeaderLayer::overriding(
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            ))
            .service(ServeDir::new(site.extras.join(directory)));
        router = router.nest_service(&format!("/{directory}"), files);
    }
    router
        .fallback(file)
        .with_state(Arc::new(site))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
}

async fn file(State(site): State<Arc<Site>>, request: Request) -> Response {
    if ![Method::GET, Method::HEAD].contains(request.method()) {
        return (
            StatusCode::METHOD_NOT_ALLOWED,
            [(header::ALLOW, "GET, HEAD")],
        )
            .into_response();
    }
    let path = request.uri().path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    match site.get(path) {
        Some(asset) if is_current(request.headers(), asset) => {
            (StatusCode::NOT_MODIFIED, headers(asset)).into_response()
        }
        Some(asset) => (headers(asset), asset.body.clone()).into_response(),
        None => match site.get("404.html") {
            Some(page) if !path.starts_with("v1/") => {
                (StatusCode::NOT_FOUND, headers(page), page.body.clone()).into_response()
            }
            _ => StatusCode::NOT_FOUND.into_response(),
        },
    }
}

fn etag(asset: &Asset) -> String {
    format!("\"{}\"", asset.sha256)
}

/// Whether the client's copy is the current one.
fn is_current(headers: &HeaderMap, asset: &Asset) -> bool {
    let current = etag(asset);
    headers
        .get_all(header::IF_NONE_MATCH)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(|tag| tag.trim().trim_start_matches("W/"))
        .any(|tag| tag == "*" || tag == current)
}

fn headers(asset: &Asset) -> [(HeaderName, HeaderValue); 6] {
    let digest = HeaderValue::from_str(&etag(asset)).expect("a digest is a valid header value");
    [
        (
            header::CONTENT_TYPE,
            HeaderValue::from_static(asset.content_type),
        ),
        (header::ETAG, digest),
        (
            header::CACHE_CONTROL,
            HeaderValue::from_static(CACHE_CONTROL),
        ),
        // Everything here is public, so web apps may read it too.
        (
            header::ACCESS_CONTROL_ALLOW_ORIGIN,
            HeaderValue::from_static("*"),
        ),
        (
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(CONTENT_SECURITY_POLICY),
        ),
        (
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ),
    ]
}
