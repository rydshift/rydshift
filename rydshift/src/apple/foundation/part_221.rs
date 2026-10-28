// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Nsurl {
    /// `Foundation.NSURL.init(fileURLWithPath:isDirectory:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(fileURLWithPath:isDirectory:relativeTo:)")
    )]
    pub fn with_file_url_with_path_is_directory_relative_to(
        platform: Platform,
        path: &str,
        is_dir: bool,
        base_url: Option<&Url>,
    ) -> Nsurl {
        let _ = (path, is_dir, base_url);
        platform.never()
    }

    /// `Foundation.NSURL.init(fileURLWithPath:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(fileURLWithPath:relativeTo:)")
    )]
    pub fn with_file_url_with_path_relative_to(
        platform: Platform,
        path: &str,
        base_url: Option<&Url>,
    ) -> Nsurl {
        let _ = (path, base_url);
        platform.never()
    }

    /// `Foundation.NSURL.init(fileURLWithPath:isDirectory:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(fileURLWithPath:isDirectory:)")
    )]
    pub fn with_file_url_with_path_is_directory(
        platform: Platform,
        path: &str,
        is_dir: bool,
    ) -> Nsurl {
        let _ = (path, is_dir);
        platform.never()
    }

    /// `Foundation.NSURL.init(fileURLWithPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(fileURLWithPath:)"))]
    pub fn with_file_url_with_path(platform: Platform, path: &str) -> Nsurl {
        let _ = path;
        platform.never()
    }

    /// `Foundation.NSURL.fileURL(withPath:isDirectory:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "fileURL(withPath:isDirectory:relativeTo:)")
    )]
    pub fn file_url_with_path_is_directory_relative_to(
        platform: Platform,
        path: &str,
        is_dir: bool,
        base_url: Option<&Url>,
    ) -> Url {
        let _ = (path, is_dir, base_url);
        platform.never()
    }

    /// `Foundation.NSURL.fileURL(withPath:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "fileURL(withPath:relativeTo:)")
    )]
    pub fn file_url_with_path_relative_to(
        platform: Platform,
        path: &str,
        base_url: Option<&Url>,
    ) -> Url {
        let _ = (path, base_url);
        platform.never()
    }

    /// `Foundation.NSURL.fileURL(withPath:isDirectory:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "fileURL(withPath:isDirectory:)")
    )]
    pub fn file_url_with_path_is_directory(platform: Platform, path: &str, is_dir: bool) -> Url {
        let _ = (path, is_dir);
        platform.never()
    }

    /// `Foundation.NSURL.fileURL(withPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fileURL(withPath:)"))]
    pub fn file_url_with_path(platform: Platform, path: &str) -> Url {
        let _ = path;
        platform.never()
    }

    /// `Foundation.NSURL.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, url_string: &str) -> Option<Nsurl> {
        let _ = url_string;
        platform.never()
    }

    /// `Foundation.NSURL.init(string:relativeTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:relativeTo:)"))]
    pub fn with_string_relative_to(
        platform: Platform,
        url_string: &str,
        base_url: Option<&Url>,
    ) -> Option<Nsurl> {
        let _ = (url_string, base_url);
        platform.never()
    }
}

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
