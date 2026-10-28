// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl HttpCookieStringPolicy {
    /// `Foundation.HTTPCookieStringPolicy.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> HttpCookieStringPolicy {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.HTTPCookieStringPolicy.sameSiteLax`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sameSiteLax"))]
    pub fn same_site_lax(platform: Platform) -> HttpCookieStringPolicy {
        platform.never()
    }

    /// `Foundation.HTTPCookieStringPolicy.sameSiteStrict`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sameSiteStrict"))]
    pub fn same_site_strict(platform: Platform) -> HttpCookieStringPolicy {
        platform.never()
    }
}

/// `Foundation.HTTPURLResponse`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.HTTPURLResponse"))]
pub struct HttpurlResponse {
    pub(crate) absent: Absent,
}

impl Clone for HttpurlResponse {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HttpurlResponse {
    /// The value as a `Foundation.URLResponse`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_url_response(&self) -> UrlResponse {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.HTTPURLResponse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<HttpurlResponse> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &HttpurlResponse) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl HttpurlResponse {
    /// `Foundation.HTTPURLResponse.statusCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "statusCode"))]
    pub fn status_code(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.HTTPURLResponse.value(forHTTPHeaderField:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "value(forHTTPHeaderField:)"))]
    pub fn value(&self, field: &str) -> Option<String> {
        let _ = field;
        match self.absent {}
    }

    /// `Foundation.HTTPURLResponse.localizedString(forStatusCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localizedString(forStatusCode:)")
    )]
    pub fn localized_string(platform: Platform, status_code: isize) -> String {
        let _ = status_code;
        platform.never()
    }

    /// `Foundation.HTTPURLResponse.init(url:mimeType:expectedContentLength:textEncodingName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:mimeType:expectedContentLength:textEncodingName:)")
    )]
    pub fn with_url_mime_type_expected_content_length_text_encoding_name(
        platform: Platform,
        url: &Url,
        mime_type: Option<&str>,
        length: isize,
        name: Option<&str>,
    ) -> HttpurlResponse {
        let _ = (url, mime_type, length, name);
        platform.never()
    }

    /// `Foundation.HTTPURLResponse.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<HttpurlResponse> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.HTTPURLResponse.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> HttpurlResponse {
        platform.never()
    }
}

/// `Foundation.IndexPath`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.IndexPath"))]
pub struct IndexPath {
    pub(crate) absent: Absent,
}

impl Clone for IndexPath {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl IndexPath {
    /// `Foundation.IndexPath.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> IndexPath {
        platform.never()
    }

    /// `Foundation.IndexPath.init(index:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(index:)"))]
    pub fn with_index(platform: Platform, index: isize) -> IndexPath {
        let _ = index;
        platform.never()
    }

    /// `Foundation.IndexPath.dropLast()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dropLast()"))]
    pub fn drop_last(&self) -> IndexPath {
        match self.absent {}
    }

    /// `Foundation.IndexPath.append(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(_:)"))]
    pub fn append_index_path(&mut self, other: &IndexPath) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexPath.append(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(_:)"))]
    pub fn append_isize(&mut self, other: isize) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexPath.appending(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appending(_:)"))]
    pub fn appending_isize(&self, other: isize) -> IndexPath {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexPath.appending(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appending(_:)"))]
    pub fn appending_index_path(&self, other: &IndexPath) -> IndexPath {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexPath.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> isize {
        let _ = index;
        match self.absent {}
    }

    /// Sets `Foundation.IndexPath.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)", set))]
    pub fn set(&mut self, index: isize, value: isize) {
        let _ = (index, value);
        match self.absent {}
    }

    /// `Foundation.IndexPath.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }
}
