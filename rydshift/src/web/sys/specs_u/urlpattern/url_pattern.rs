// What `urlpattern` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `URLPattern`: [MDN](https://developer.mozilla.org/docs/Web/API/URLPattern).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "URLPattern"))]
pub struct UrlPattern {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for UrlPattern {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UrlPattern {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UrlPattern {}

impl Handle for UrlPattern {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UrlPattern {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "URLPattern"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UrlPattern {
    /// `new URLPattern(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.URLPattern`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "URLPattern", throws))]
    pub fn new_with_url_pattern_input_and_str(
        scope: &Global,
        feature: crate::web::sys::features::UrlPattern,
        input: UrlPatternInput,
        base_url: &str,
    ) -> Result<UrlPattern, TypeError> {
        let _ = (feature, input, base_url);
        match scope.absent {}
    }

    /// `new URLPattern(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.URLPattern`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "URLPattern", throws))]
    pub fn new_with_url_pattern_input_and_str_and_url_pattern_options(
        scope: &Global,
        feature: crate::web::sys::features::UrlPattern,
        input: UrlPatternInput,
        base_url: &str,
        options: &UrlPatternOptions,
    ) -> Result<UrlPattern, TypeError> {
        let _ = (feature, input, base_url, options);
        match scope.absent {}
    }

    /// `new URLPattern(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.URLPattern`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "URLPattern", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::UrlPattern,
    ) -> Result<UrlPattern, TypeError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `new URLPattern(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.URLPattern`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "URLPattern", throws))]
    pub fn new_with_url_pattern_input(
        scope: &Global,
        feature: crate::web::sys::features::UrlPattern,
        input: UrlPatternInput,
    ) -> Result<UrlPattern, TypeError> {
        let _ = (feature, input);
        match scope.absent {}
    }

    /// `new URLPattern(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.URLPattern`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "URLPattern", throws))]
    pub fn new_with_url_pattern_input_and_url_pattern_options(
        scope: &Global,
        feature: crate::web::sys::features::UrlPattern,
        input: UrlPatternInput,
        options: &UrlPatternOptions,
    ) -> Result<UrlPattern, TypeError> {
        let _ = (feature, input, options);
        match scope.absent {}
    }

    /// `URLPattern.test`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.test`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "test", throws))]
    pub fn test(&self) -> Result<bool, TypeError> {
        match self.absent {}
    }

    /// `URLPattern.test`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.test`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "test", throws))]
    pub fn test_with_input(&self, input: UrlPatternInput) -> Result<bool, TypeError> {
        let _ = input;
        match self.absent {}
    }

    /// `URLPattern.test`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.test`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "test", throws))]
    pub fn test_with_input_and_base_url(
        &self,
        input: UrlPatternInput,
        base_url: &str,
    ) -> Result<bool, TypeError> {
        let _ = (input, base_url);
        match self.absent {}
    }

    /// `URLPattern.exec`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.exec`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "exec", throws))]
    pub fn exec(&self) -> Result<Option<UrlPatternResult>, TypeError> {
        match self.absent {}
    }

    /// `URLPattern.exec`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.exec`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "exec", throws))]
    pub fn exec_with_input(
        &self,
        input: UrlPatternInput,
    ) -> Result<Option<UrlPatternResult>, TypeError> {
        let _ = input;
        match self.absent {}
    }
}
