pub mod web_api;

// #### Routing side #########################################################
#[derive(Debug)]
pub struct Params {
    pub slug: String,
}

#[derive(Debug)]
pub struct LoadContext {
    pub params: Params,
    // later: pub url: String, pub fetch: JsFetch, …
}

// #### Response side ########################################################
#[derive(Debug)]
pub enum LoadResult<T> {
    Ok(T),
    Redirect(String), // location
    Error(u16),       // status
}
