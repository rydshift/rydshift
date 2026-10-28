// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlFormatStyleComponentDisplayOption {
    /// `Foundation.URL.FormatStyle.ComponentDisplayOption.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.ComponentDisplayOption.always`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "always"))]
    pub fn always(platform: Platform) -> UrlFormatStyleComponentDisplayOption {
        platform.never()
    }

    /// `Foundation.URL.FormatStyle.ComponentDisplayOption.never`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "never"))]
    pub fn never_(platform: Platform) -> UrlFormatStyleComponentDisplayOption {
        platform.never()
    }

    /// `Foundation.URL.FormatStyle.ComponentDisplayOption.omitIfHTTPFamily`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitIfHTTPFamily"))]
    pub fn omit_if_http_family(platform: Platform) -> UrlFormatStyleComponentDisplayOption {
        platform.never()
    }

    /// `Foundation.URL.FormatStyle.ComponentDisplayOption.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.URL.FormatStyle.HostDisplayOption`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URL.FormatStyle.HostDisplayOption")
)]
pub struct UrlFormatStyleHostDisplayOption {
    absent: Absent,
}

impl Clone for UrlFormatStyleHostDisplayOption {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlFormatStyleHostDisplayOption {
    /// `Foundation.URL.FormatStyle.HostDisplayOption.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.HostDisplayOption.always`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "always"))]
    pub fn always(platform: Platform) -> UrlFormatStyleHostDisplayOption {
        platform.never()
    }

    /// `Foundation.URL.FormatStyle.HostDisplayOption.never`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "never"))]
    pub fn never_(platform: Platform) -> UrlFormatStyleHostDisplayOption {
        platform.never()
    }

    /// `Foundation.URL.FormatStyle.HostDisplayOption.omitIfHTTPFamily`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "omitIfHTTPFamily"))]
    pub fn omit_if_http_family(platform: Platform) -> UrlFormatStyleHostDisplayOption {
        platform.never()
    }

    /// `Foundation.URL.FormatStyle.HostDisplayOption.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.URL.ParseStrategy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URL.ParseStrategy")
)]
pub struct UrlParseStrategy {
    absent: Absent,
}

impl Clone for UrlParseStrategy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlParseStrategy {
    /// `Foundation.URL.ParseStrategy.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URL.ParseStrategy.parse(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "parse(_:)", throws))]
    pub fn parse(&self, value: &str) -> Result<Url, Error> {
        let _ = value;
        match self.absent {}
    }
}

/// `Foundation.URLProtectionSpace`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLProtectionSpace")
)]
pub struct UrlProtectionSpace {
    absent: Absent,
}

impl Clone for UrlProtectionSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlProtectionSpace {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLProtectionSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlProtectionSpace> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlProtectionSpace) -> bool {
        let _ = other;
        match self.absent {}
    }
}
