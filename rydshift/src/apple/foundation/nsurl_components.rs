// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSURLComponents`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSURLComponents"))]
pub struct NsurlComponents {
    pub(crate) absent: Absent,
}

impl Clone for NsurlComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsurlComponents {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSURLComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsurlComponents> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsurlComponents) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsurlComponents {
    /// `Foundation.NSURLComponents.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsurlComponents {
        platform.never()
    }

    /// `Foundation.NSURLComponents.init(url:resolvingAgainstBaseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:resolvingAgainstBaseURL:)")
    )]
    pub fn with_url_resolving_against_base_url(
        platform: Platform,
        url: &Url,
        resolve: bool,
    ) -> Option<NsurlComponents> {
        let _ = (url, resolve);
        platform.never()
    }

    /// `Foundation.NSURLComponents.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, url_string: &str) -> Option<NsurlComponents> {
        let _ = url_string;
        platform.never()
    }

    /// `Foundation.NSURLComponents.init(string:encodingInvalidCharacters:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(string:encodingInvalidCharacters:)")
    )]
    pub fn with_string_encoding_invalid_characters(
        platform: Platform,
        url_string: &str,
        encoding_invalid_characters: bool,
    ) -> Option<NsurlComponents> {
        let _ = (url_string, encoding_invalid_characters);
        platform.never()
    }

    /// `Foundation.NSURLComponents.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.url(relativeTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "url(relativeTo:)"))]
    pub fn url_relative_to(&self, base_url: Option<&Url>) -> Option<Url> {
        let _ = base_url;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.string`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "string"))]
    pub fn string(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.scheme`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scheme"))]
    pub fn scheme(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.scheme`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scheme", set))]
    pub fn set_scheme(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "user"))]
    pub fn user(&self) -> Option<String> {
        match self.absent {}
    }
}

impl NsurlComponents {
    /// Sets `Foundation.NSURLComponents.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "user", set))]
    pub fn set_user(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.password`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "password"))]
    pub fn password(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.password`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "password", set))]
    pub fn set_password(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.host`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "host"))]
    pub fn host(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.host`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "host", set))]
    pub fn set_host(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.port`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "port"))]
    pub fn port(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.port`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "port", set))]
    pub fn set_port(&self, value: Option<&NsNumber>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path"))]
    pub fn path(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path", set))]
    pub fn set_path(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.query`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "query"))]
    pub fn query(&self) -> Option<String> {
        match self.absent {}
    }
}
