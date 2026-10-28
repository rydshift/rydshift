// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Url {
    /// `Foundation.URL.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, string: &str) -> Option<Url> {
        let _ = string;
        platform.never()
    }

    /// `Foundation.URL.init(string:relativeTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:relativeTo:)"))]
    pub fn with_string_relative_to(
        platform: Platform,
        string: &str,
        url: Option<&Url>,
    ) -> Option<Url> {
        let _ = (string, url);
        platform.never()
    }

    /// `Foundation.URL.init(string:encodingInvalidCharacters:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(string:encodingInvalidCharacters:)")
    )]
    pub fn with_string_encoding_invalid_characters(
        platform: Platform,
        string: &str,
        encoding_invalid_characters: bool,
    ) -> Option<Url> {
        let _ = (string, encoding_invalid_characters);
        platform.never()
    }

    /// `Foundation.URL.init(dataRepresentation:relativeTo:isAbsolute:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(dataRepresentation:relativeTo:isAbsolute:)")
    )]
    pub fn with_data_representation_relative_to_is_absolute(
        platform: Platform,
        data_representation: &[u8],
        base: Option<&Url>,
        is_absolute: bool,
    ) -> Option<Url> {
        let _ = (data_representation, base, is_absolute);
        platform.never()
    }

    /// `Foundation.URL.init(resolvingAliasFileAt:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(resolvingAliasFileAt:options:)", throws)
    )]
    pub fn with_resolving_alias_file_at_options(
        platform: Platform,
        url: &Url,
        options: NsurlBookmarkResolutionOptions,
    ) -> Result<Url, Error> {
        let _ = (url, options);
        platform.never()
    }

    /// `Foundation.URL.dataRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataRepresentation"))]
    pub fn data_representation(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.URL.absoluteString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "absoluteString"))]
    pub fn absolute_string(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.relativeString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "relativeString"))]
    pub fn relative_string(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.baseURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseURL"))]
    pub fn base_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.URL.absoluteURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "absoluteURL"))]
    pub fn absolute_url(&self) -> Url {
        match self.absent {}
    }
}

impl Url {
    /// `Foundation.URL.scheme`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scheme"))]
    pub fn scheme(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URL.isFileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFileURL"))]
    pub fn is_file_url(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.URL.host(percentEncoded:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "host(percentEncoded:)"))]
    pub fn host(&self, percent_encoded: bool) -> Option<String> {
        let _ = percent_encoded;
        match self.absent {}
    }

    /// `Foundation.URL.port`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "port"))]
    pub fn port(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URL.user(percentEncoded:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "user(percentEncoded:)"))]
    pub fn user(&self, percent_encoded: bool) -> Option<String> {
        let _ = percent_encoded;
        match self.absent {}
    }

    /// `Foundation.URL.password(percentEncoded:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "password(percentEncoded:)"))]
    pub fn password(&self, percent_encoded: bool) -> Option<String> {
        let _ = percent_encoded;
        match self.absent {}
    }

    /// `Foundation.URL.path(percentEncoded:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(percentEncoded:)"))]
    pub fn path(&self, percent_encoded: bool) -> String {
        let _ = percent_encoded;
        match self.absent {}
    }

    /// `Foundation.URL.relativePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "relativePath"))]
    pub fn relative_path(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.query(percentEncoded:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "query(percentEncoded:)"))]
    pub fn query(&self, percent_encoded: bool) -> Option<String> {
        let _ = percent_encoded;
        match self.absent {}
    }

    /// `Foundation.URL.fragment(percentEncoded:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fragment(percentEncoded:)"))]
    pub fn fragment(&self, percent_encoded: bool) -> Option<String> {
        let _ = percent_encoded;
        match self.absent {}
    }
}
