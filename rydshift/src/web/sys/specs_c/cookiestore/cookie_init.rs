// What `cookiestore` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `CookieInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct CookieInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "value"))]
    pub value: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expires"))]
    pub expires: Option<Option<f64>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "domain"))]
    pub domain: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "path"))]
    pub path: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sameSite"))]
    pub same_site: Option<CookieSameSite>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "partitioned"))]
    pub partitioned: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "maxAge"))]
    pub max_age: Option<Option<i64>>,
}

/// The dictionary `CookieStoreDeleteOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct CookieStoreDeleteOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "domain"))]
    pub domain: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "path"))]
    pub path: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "partitioned"))]
    pub partitioned: Option<bool>,
}

/// The dictionary `CookieChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CookieChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "changed"))]
    pub changed: Option<Vec<CookieListItem>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "deleted"))]
    pub deleted: Option<Vec<CookieListItem>>,
}

/// The dictionary `ExtendableCookieChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ExtendableCookieChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "changed"))]
    pub changed: Option<Vec<CookieListItem>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "deleted"))]
    pub deleted: Option<Vec<CookieListItem>>,
}

/// The enumeration `CookieSameSite`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CookieSameSite {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "strict"))]
    Strict,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "lax"))]
    Lax,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
}
