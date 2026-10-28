//! Fetching over the network, as futures.

use crate::web::Error;
use crate::web::sys::{Global, Response};

/// `fetch(url)`: the response, once its headers have arrived.
pub async fn get(scope: &Global, url: &str) -> Result<Response, Error> {
    Ok(scope.fetch(url.into()).await?)
}

/// The body of `fetch(url)`, read as text.
pub async fn get_text(scope: &Global, url: &str) -> Result<String, Error> {
    let response = get(scope, url).await?;
    Ok(response.text().await?)
}
