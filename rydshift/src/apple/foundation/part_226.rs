// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Nsurl {
    /// `Foundation.NSURL.init(string:encodingInvalidCharacters:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(string:encodingInvalidCharacters:)")
    )]
    pub fn with_string_encoding_invalid_characters(
        platform: Platform,
        url_string: &str,
        encoding_invalid_characters: bool,
    ) -> Option<Nsurl> {
        let _ = (url_string, encoding_invalid_characters);
        platform.never()
    }

    /// `Foundation.NSURL.init(dataRepresentation:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(dataRepresentation:relativeTo:)")
    )]
    pub fn with_data_representation_relative_to(
        platform: Platform,
        data: &[u8],
        base_url: Option<&Url>,
    ) -> Nsurl {
        let _ = (data, base_url);
        platform.never()
    }

    /// `Foundation.NSURL.init(absoluteURLWithDataRepresentation:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(absoluteURLWithDataRepresentation:relativeTo:)")
    )]
    pub fn with_absolute_url_with_data_representation_relative_to(
        platform: Platform,
        data: &[u8],
        base_url: Option<&Url>,
    ) -> Nsurl {
        let _ = (data, base_url);
        platform.never()
    }

    /// `Foundation.NSURL.absoluteURL(withDataRepresentation:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "absoluteURL(withDataRepresentation:relativeTo:)")
    )]
    pub fn absolute_url_with_data_representation_relative_to(
        platform: Platform,
        data: &[u8],
        base_url: Option<&Url>,
    ) -> Url {
        let _ = (data, base_url);
        platform.never()
    }

    /// `Foundation.NSURL.dataRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataRepresentation"))]
    pub fn data_representation(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.NSURL.absoluteString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "absoluteString"))]
    pub fn absolute_string(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.relativeString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "relativeString"))]
    pub fn relative_string(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSURL.baseURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseURL"))]
    pub fn base_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURL.absoluteURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "absoluteURL"))]
    pub fn absolute_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURL.scheme`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scheme"))]
    pub fn scheme(&self) -> Option<String> {
        match self.absent {}
    }
}

impl Nsurl {
    /// `Foundation.NSURL.resourceSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resourceSpecifier"))]
    pub fn resource_specifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.host`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "host"))]
    pub fn host(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.port`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "port"))]
    pub fn port(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    /// `Foundation.NSURL.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "user"))]
    pub fn user(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.password`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "password"))]
    pub fn password(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path"))]
    pub fn path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.fragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fragment"))]
    pub fn fragment(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.query`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "query"))]
    pub fn query(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.relativePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "relativePath"))]
    pub fn relative_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.hasDirectoryPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasDirectoryPath"))]
    pub fn has_directory_path(&self) -> bool {
        match self.absent {}
    }
}
