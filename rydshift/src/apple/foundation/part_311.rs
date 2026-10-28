// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlFormatStyle {
    /// `Foundation.URL.FormatStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.scheme(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scheme(_:)"))]
    pub fn scheme(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.user(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "user(_:)"))]
    pub fn user(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.password(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "password(_:)"))]
    pub fn password(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.host(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "host(_:)"))]
    pub fn host(&self, strategy: &UrlFormatStyleHostDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.port(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "port(_:)"))]
    pub fn port(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.path(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(_:)"))]
    pub fn path(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.query(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "query(_:)"))]
    pub fn query(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.fragment(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fragment(_:)"))]
    pub fn fragment(&self, strategy: &UrlFormatStyleComponentDisplayOption) -> UrlFormatStyle {
        let _ = strategy;
        match self.absent {}
    }

    /// `Foundation.URL.FormatStyle.parseStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parseStrategy"))]
    pub fn parse_strategy(&self) -> UrlParseStrategy {
        match self.absent {}
    }
}

impl UrlFormatStyle {
    /// `Foundation.URL.FormatStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &Url) -> String {
        let _ = value;
        match self.absent {}
    }
}

/// `Foundation.URL.FormatStyle.Component`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.URL.FormatStyle.Component")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UrlFormatStyleComponent {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scheme"))]
    Scheme,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "user"))]
    User,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "password"))]
    Password,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "host"))]
    Host,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "port"))]
    Port,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "path"))]
    Path,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "query"))]
    Query,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fragment"))]
    Fragment,
}

/// `Foundation.URL.FormatStyle.ComponentDisplayOption`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URL.FormatStyle.ComponentDisplayOption")
)]
pub struct UrlFormatStyleComponentDisplayOption {
    pub(crate) absent: Absent,
}

impl Clone for UrlFormatStyleComponentDisplayOption {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
    pub(crate) absent: Absent,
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
    pub(crate) absent: Absent,
}

impl Clone for UrlParseStrategy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
