//! The registry as a client sees it.

use crate::package::Package;
use axum::{
    Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
};
use http_body_util::BodyExt;
use incular_registry::{
    Icons, IconsError, Site, http,
    schema::{Index, Item},
};
use std::{fs, path::Path};
use tempfile::TempDir;
use tower::ServiceExt;

fn app() -> Router {
    http::router(Site::render(&Package::new().catalog(), None).expect("the site renders"))
}

async fn send(request: Request<Body>) -> Response<Body> {
    app().oneshot(request).await.expect("the service answers")
}

async fn get(path: &str) -> Response<Body> {
    send(Request::get(path).body(Body::empty()).expect("a request")).await
}

async fn body(response: Response<Body>) -> Vec<u8> {
    let body = response.into_body().collect().await.expect("a full body");
    body.to_bytes().to_vec()
}

fn header(response: &Response<Body>, name: header::HeaderName) -> &str {
    response.headers()[name].to_str().expect("a text header")
}

#[tokio::test]
async fn a_client_can_follow_the_index_to_an_item() {
    let index = get("/v1/index.json").await;
    assert_eq!(index.status(), StatusCode::OK);
    assert_eq!(header(&index, header::CONTENT_TYPE), "application/json");
    let index: Index = serde_json::from_slice(&body(index).await).expect("an index");
    assert_eq!(index.schema, 1);
    for summary in index.items {
        let item = get(&format!("/v1/items/{}.json", summary.name)).await;
        let item: Item = serde_json::from_slice(&body(item).await).expect("an item");
        assert_eq!(item.summary, summary);
    }
}

#[tokio::test]
async fn an_unchanged_file_is_not_sent_again() {
    let path = "/v1/index.json";
    let first = get(path).await;
    let tag = header(&first, header::ETAG).to_owned();
    for sent in [
        tag.clone(),
        format!("W/{tag}"),
        format!("\"old\", {tag}"),
        "*".into(),
    ] {
        let request = Request::get(path)
            .header(header::IF_NONE_MATCH, &sent)
            .body(Body::empty())
            .expect("a request");
        let second = send(request).await;
        assert_eq!(second.status(), StatusCode::NOT_MODIFIED, "{sent}");
        assert_eq!(header(&second, header::ETAG), tag);
        assert!(body(second).await.is_empty());
    }
    let request = Request::get(path)
        .header(header::IF_NONE_MATCH, "\"old\"")
        .body(Body::empty())
        .expect("a request");
    assert_eq!(send(request).await.status(), StatusCode::OK);
}

#[tokio::test]
async fn text_is_compressed_when_the_client_accepts_it() {
    let request = Request::get("/")
        .header(header::ACCEPT_ENCODING, "gzip")
        .body(Body::empty())
        .expect("a request");
    let response = send(request).await;
    assert_eq!(header(&response, header::CONTENT_ENCODING), "gzip");
}

#[tokio::test]
async fn pages_show_sources_escaped() {
    let page = get("/items/card_list.html").await;
    assert_eq!(page.status(), StatusCode::OK);
    assert!(header(&page, header::CONTENT_SECURITY_POLICY).contains("default-src 'none'"));
    let page = String::from_utf8(body(page).await).expect("text");
    assert!(page.contains("&lt;example&gt; &amp; more"));
    assert!(page.contains("cargo incular add card_list"));
}

#[tokio::test]
async fn missing_and_strange_paths_are_not_found() {
    for path in [
        "/v1/items/gone.json",
        "/nothing",
        "/../Cargo.toml",
        "/%2e%2e/Cargo.toml",
        "//v1/items",
    ] {
        assert_eq!(get(path).await.status(), StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn only_reading_is_allowed() {
    let request = Request::post("/v1/index.json")
        .body(Body::empty())
        .expect("a request");
    let response = send(request).await;
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(header(&response, header::ALLOW), "GET, HEAD");
    let request = Request::head("/v1/index.json")
        .body(Body::empty())
        .expect("a request");
    let response = send(request).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(body(response).await.is_empty());
}

#[tokio::test]
async fn a_load_balancer_can_check_health() {
    assert_eq!(get("/healthz").await.status(), StatusCode::OK);
}

/// What `import-icons` writes, for two libraries of one maker.
fn icons() -> TempDir {
    let library = |name: &str, conditions: &str| {
        format!(
            "{{\"name\": \"{name}\", \"title\": \"<{name}>\", \"maker\": \"Ada & Co\", \"category\": \
             \"Emoji\", \"count\": 1234, \"colorful\": true, \"author\": {{\"name\": \"Ada\", \"url\": \
             null}}, \"license\": {{\"name\": \"MIT\", \"url\": \"https://example.com\"}}, \
             \"conditions\": {conditions}}}"
        )
    };
    let directory = tempfile::tempdir().expect("a directory");
    let write = |path: &str, text: &str| {
        let path = directory.path().join("v1/icons").join(path);
        fs::create_dir_all(path.parent().expect("a directory")).expect("a directory");
        fs::write(path, text).expect("the file is written");
    };
    write(
        "index.json",
        &format!(
            "{{\"schema\": 1, \"sets\": [{}, {}]}}",
            library("one", "null"),
            library("two", "\"Be kind.\"")
        ),
    );
    write("one/index.json", "{}");
    directory
}

async fn get_with_icons(root: &Path, path: &str) -> Response<Body> {
    let icons = Icons::load(root).expect("the icons");
    let site = Site::render(&Package::new().catalog(), Some(&icons)).expect("the site renders");
    let request = Request::get(path).body(Body::empty()).expect("a request");
    http::router(site)
        .oneshot(request)
        .await
        .expect("the service answers")
}

#[tokio::test]
async fn icons_are_listed_by_maker_and_library() {
    let icons = icons();
    let text = async |path: &str| {
        let page = get_with_icons(icons.path(), path).await;
        assert_eq!(page.status(), StatusCode::OK, "{path}");
        String::from_utf8(body(page).await).expect("text")
    };
    assert!(text("/").await.contains("2,468 icons from 2 libraries"));
    let page = text("/icons/index.html").await;
    assert_eq!(page.matches("Ada &amp; Co").count(), 1);
    assert!(page.contains("<a href=\"two.html\">&lt;two&gt;</a>"));
    let page = text("/icons/two.html").await;
    assert!(page.contains("data-library=\"two\"") && page.contains("Be kind."));
    assert!(text("/icons.js").await.contains("v1/icons/"));
    assert_eq!(
        get("/icons/index.html").await.status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn icons_are_served_from_their_directory() {
    let icons = icons();
    fs::write(icons.path().join("secret.txt"), "secret").expect("the file is written");
    let file = get_with_icons(icons.path(), "/v1/icons/one/index.json").await;
    assert_eq!(file.status(), StatusCode::OK);
    assert_eq!(header(&file, header::CONTENT_TYPE), "application/json");
    assert_eq!(header(&file, header::ACCESS_CONTROL_ALLOW_ORIGIN), "*");
    assert_eq!(header(&file, header::X_CONTENT_TYPE_OPTIONS), "nosniff");
    assert_eq!(body(file).await, b"{}");
    for path in [
        "/v1/icons/one/9.json",
        "/v1/icons/../../secret.txt",
        "/v1/icons/%2e%2e/%2e%2e/secret.txt",
    ] {
        let file = get_with_icons(icons.path(), path).await;
        assert_eq!(file.status(), StatusCode::NOT_FOUND, "{path}");
    }
}

#[test]
fn icons_must_be_where_they_are_said_to_be() {
    let directory = tempfile::tempdir().expect("a directory");
    let missing = Icons::load(directory.path()).expect_err("no icons");
    assert!(matches!(missing, IconsError::Read { .. }), "{missing}");
    let icons = icons();
    fs::write(icons.path().join("v1/icons/index.json"), "[]").expect("the file is written");
    let damaged = Icons::load(icons.path()).expect_err("no index");
    assert!(matches!(damaged, IconsError::Parse { .. }), "{damaged}");
}
