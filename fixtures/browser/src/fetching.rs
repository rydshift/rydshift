//! Fetching with options, reading a response, and URLs.

use rydshift::web::Error;
use rydshift::web::host::JsValue;
use rydshift::web::sys::{BodyInit, Global, HeadersInit, RequestInfo, RequestInit, Url};

/// Posts `body` as text with a header, and gives the status and what came back.
pub async fn post(scope: &Global, url: &str, body: &str) -> Result<(u16, String), Error> {
    let init = RequestInit {
        method: Some("POST".to_string()),
        headers: Some(HeadersInit::StringRecord(vec![(
            "content-type".to_string(),
            "text/plain".to_string(),
        )])),
        body: Some(Some(BodyInit::String(body.to_string()))),
        ..RequestInit::default()
    };
    let response = scope
        .fetch_with_init(RequestInfo::String(url.to_string()), &init)
        .await?;
    let status = response.status();
    let text = response.text().await?;
    Ok((status, text))
}

/// The JSON of `url`, as any value of the platform.
pub async fn json(scope: &Global, url: &str) -> Result<JsValue, Error> {
    let response = rydshift::web::net::get(scope, url).await?;
    Ok(response.json().await?)
}

/// A query parameter of `href`, or why `href` is no URL.
pub fn parameter(scope: &Global, href: &str, name: &str) -> Result<Option<String>, Error> {
    let url = Url::new(scope, href)?;
    Ok(url.search_params().get(name))
}

/// Uploads bytes, and gives back the bytes of the answer.
pub async fn upload(scope: &Global, url: &str, bytes: Vec<u8>) -> Result<Vec<u8>, Error> {
    let init = RequestInit {
        method: Some("PUT".to_string()),
        body: Some(Some(BodyInit::BufferSource(bytes))),
        ..RequestInit::default()
    };
    let response = scope
        .fetch_with_init(RequestInfo::String(url.to_string()), &init)
        .await?;
    Ok(response.array_buffer().await?)
}
