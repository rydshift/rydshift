// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSURL`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSURL"))]
pub struct Nsurl {
    pub(crate) absent: Absent,
}

impl Clone for Nsurl {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Nsurl {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Nsurl> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Nsurl) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
