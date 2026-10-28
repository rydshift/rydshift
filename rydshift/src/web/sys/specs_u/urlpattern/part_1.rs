// What `urlpattern` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl UrlPattern {
    /// `URLPattern.exec`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.exec`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "exec", throws))]
    pub fn exec_with_input_and_base_url(
        &self,
        input: UrlPatternInput,
        base_url: &str,
    ) -> Result<Option<UrlPatternResult>, TypeError> {
        let _ = (input, base_url);
        match self.absent {}
    }

    /// `URLPattern.protocol`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.protocol`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "protocol"))]
    pub fn protocol(&self) -> String {
        match self.absent {}
    }

    /// `URLPattern.username`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.username`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "username"))]
    pub fn username(&self) -> String {
        match self.absent {}
    }

    /// `URLPattern.password`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.password`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "password"))]
    pub fn password(&self) -> String {
        match self.absent {}
    }

    /// `URLPattern.hostname`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.hostname`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hostname"))]
    pub fn hostname(&self) -> String {
        match self.absent {}
    }

    /// `URLPattern.port`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.port`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "port"))]
    pub fn port(&self) -> String {
        match self.absent {}
    }

    /// `URLPattern.pathname`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.pathname`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pathname"))]
    pub fn pathname(&self) -> String {
        match self.absent {}
    }

    /// `URLPattern.search`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.search`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "search"))]
    pub fn search(&self) -> String {
        match self.absent {}
    }

    /// `URLPattern.hash`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.hash`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hash"))]
    pub fn hash(&self) -> String {
        match self.absent {}
    }

    /// `URLPattern.hasRegExpGroups`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.hasRegExpGroups`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hasRegExpGroups"))]
    pub fn has_reg_exp_groups(
        &self,
        feature: crate::web::sys::features::UrlPatternHasRegExpGroups,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `URLPatternInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct UrlPatternInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "protocol"))]
    pub protocol: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "username"))]
    pub username: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "password"))]
    pub password: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hostname"))]
    pub hostname: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "port"))]
    pub port: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pathname"))]
    pub pathname: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "search"))]
    pub search: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hash"))]
    pub hash: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "baseURL"))]
    pub base_url: Option<String>,
}

/// The dictionary `URLPatternOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct UrlPatternOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ignoreCase"))]
    pub ignore_case: Option<bool>,
}

/// The dictionary `URLPatternResult`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct UrlPatternResult {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "inputs"))]
    pub inputs: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "protocol"))]
    pub protocol: Option<UrlPatternComponentResult>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "username"))]
    pub username: Option<UrlPatternComponentResult>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "password"))]
    pub password: Option<UrlPatternComponentResult>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hostname"))]
    pub hostname: Option<UrlPatternComponentResult>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "port"))]
    pub port: Option<UrlPatternComponentResult>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pathname"))]
    pub pathname: Option<UrlPatternComponentResult>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "search"))]
    pub search: Option<UrlPatternComponentResult>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hash"))]
    pub hash: Option<UrlPatternComponentResult>,
}

/// The dictionary `URLPatternComponentResult`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct UrlPatternComponentResult {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "input"))]
    pub input: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "groups"))]
    pub groups: Option<Vec<(String, Option<String>)>>,
}
