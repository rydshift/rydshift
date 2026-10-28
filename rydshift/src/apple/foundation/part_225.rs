// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsurlComponents {
    /// Sets `Foundation.NSURLComponents.query`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "query", set))]
    pub fn set_query(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.fragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fragment"))]
    pub fn fragment(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.fragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fragment", set))]
    pub fn set_fragment(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.percentEncodedUser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedUser"))]
    pub fn percent_encoded_user(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.percentEncodedUser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedUser", set))]
    pub fn set_percent_encoded_user(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.percentEncodedPassword`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedPassword"))]
    pub fn percent_encoded_password(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.percentEncodedPassword`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "percentEncodedPassword", set)
    )]
    pub fn set_percent_encoded_password(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.percentEncodedPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedPath"))]
    pub fn percent_encoded_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.percentEncodedPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedPath", set))]
    pub fn set_percent_encoded_path(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.percentEncodedQuery`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedQuery"))]
    pub fn percent_encoded_query(&self) -> Option<String> {
        match self.absent {}
    }
}

impl NsurlComponents {
    /// Sets `Foundation.NSURLComponents.percentEncodedQuery`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedQuery", set))]
    pub fn set_percent_encoded_query(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.percentEncodedFragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedFragment"))]
    pub fn percent_encoded_fragment(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.percentEncodedFragment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "percentEncodedFragment", set)
    )]
    pub fn set_percent_encoded_fragment(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.encodedHost`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "encodedHost"))]
    pub fn encoded_host(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.encodedHost`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "encodedHost", set))]
    pub fn set_encoded_host(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.rangeOfScheme`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeOfScheme"))]
    pub fn range_of_scheme(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.rangeOfUser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeOfUser"))]
    pub fn range_of_user(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.rangeOfPassword`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeOfPassword"))]
    pub fn range_of_password(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.rangeOfHost`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeOfHost"))]
    pub fn range_of_host(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.rangeOfPort`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeOfPort"))]
    pub fn range_of_port(&self) -> NsRange {
        match self.absent {}
    }
}

impl NsurlComponents {
    /// `Foundation.NSURLComponents.rangeOfPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeOfPath"))]
    pub fn range_of_path(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.rangeOfQuery`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeOfQuery"))]
    pub fn range_of_query(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.rangeOfFragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeOfFragment"))]
    pub fn range_of_fragment(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.queryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "queryItems"))]
    pub fn query_items(&self) -> Option<Vec<UrlQueryItem>> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.queryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "queryItems", set))]
    pub fn set_query_items(&self, value: Option<&[&UrlQueryItem]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.percentEncodedQueryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedQueryItems"))]
    pub fn percent_encoded_query_items(&self) -> Option<Vec<UrlQueryItem>> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.percentEncodedQueryItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "percentEncodedQueryItems", set)
    )]
    pub fn set_percent_encoded_query_items(&self, value: Option<&[&UrlQueryItem]>) {
        let _ = value;
        match self.absent {}
    }
}

/// `Foundation.NSURLConnection`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSURLConnection"))]
pub struct NsurlConnection {
    pub(crate) absent: Absent,
}

impl Clone for NsurlConnection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsurlConnection {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSURLConnection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsurlConnection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsurlConnection) -> bool {
        let _ = other;
        match self.absent {}
    }
}
