// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlComponents {
    /// `Foundation.URLComponents.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlComponents {
        platform.never()
    }

    /// `Foundation.URLComponents.init(url:resolvingAgainstBaseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:resolvingAgainstBaseURL:)")
    )]
    pub fn with_url_resolving_against_base_url(
        platform: Platform,
        url: &Url,
        resolve: bool,
    ) -> Option<UrlComponents> {
        let _ = (url, resolve);
        platform.never()
    }

    /// `Foundation.URLComponents.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, string: &str) -> Option<UrlComponents> {
        let _ = string;
        platform.never()
    }

    /// `Foundation.URLComponents.init(string:encodingInvalidCharacters:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(string:encodingInvalidCharacters:)")
    )]
    pub fn with_string_encoding_invalid_characters(
        platform: Platform,
        string: &str,
        encoding_invalid_characters: bool,
    ) -> Option<UrlComponents> {
        let _ = (string, encoding_invalid_characters);
        platform.never()
    }

    /// `Foundation.URLComponents.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.URLComponents.url(relativeTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "url(relativeTo:)"))]
    pub fn url_relative_to(&self, base: Option<&Url>) -> Option<Url> {
        let _ = base;
        match self.absent {}
    }

    /// `Foundation.URLComponents.string`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "string"))]
    pub fn string(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLComponents.scheme`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scheme"))]
    pub fn scheme(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.scheme`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scheme", set))]
    pub fn set_scheme(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "user"))]
    pub fn user(&self) -> Option<String> {
        match self.absent {}
    }
}

impl UrlComponents {
    /// Sets `Foundation.URLComponents.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "user", set))]
    pub fn set_user(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.password`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "password"))]
    pub fn password(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.password`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "password", set))]
    pub fn set_password(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.host`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "host"))]
    pub fn host(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.host`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "host", set))]
    pub fn set_host(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.port`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "port"))]
    pub fn port(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.port`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "port", set))]
    pub fn set_port(&mut self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path"))]
    pub fn path(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path", set))]
    pub fn set_path(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.query`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "query"))]
    pub fn query(&self) -> Option<String> {
        match self.absent {}
    }
}

impl UrlComponents {
    /// Sets `Foundation.URLComponents.query`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "query", set))]
    pub fn set_query(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.fragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fragment"))]
    pub fn fragment(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.fragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fragment", set))]
    pub fn set_fragment(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.percentEncodedUser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedUser"))]
    pub fn percent_encoded_user(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.percentEncodedUser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedUser", set))]
    pub fn set_percent_encoded_user(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.percentEncodedPassword`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedPassword"))]
    pub fn percent_encoded_password(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.percentEncodedPassword`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "percentEncodedPassword", set)
    )]
    pub fn set_percent_encoded_password(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.encodedHost`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "encodedHost"))]
    pub fn encoded_host(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.encodedHost`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "encodedHost", set))]
    pub fn set_encoded_host(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.percentEncodedPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedPath"))]
    pub fn percent_encoded_path(&self) -> String {
        match self.absent {}
    }
}
