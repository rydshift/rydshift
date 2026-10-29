// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UrlComponents {
    /// Sets `Foundation.URLComponents.percentEncodedPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedPath", set))]
    pub fn set_percent_encoded_path(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.percentEncodedQuery`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedQuery"))]
    pub fn percent_encoded_query(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.percentEncodedQuery`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedQuery", set))]
    pub fn set_percent_encoded_query(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.percentEncodedFragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedFragment"))]
    pub fn percent_encoded_fragment(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.percentEncodedFragment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "percentEncodedFragment", set)
    )]
    pub fn set_percent_encoded_fragment(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.queryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "queryItems"))]
    pub fn query_items(&self) -> Option<Vec<UrlQueryItem>> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.queryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "queryItems", set))]
    pub fn set_query_items(&mut self, value: Option<&[&UrlQueryItem]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.percentEncodedQueryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedQueryItems"))]
    pub fn percent_encoded_query_items(&self) -> Option<Vec<UrlQueryItem>> {
        match self.absent {}
    }

    /// Sets `Foundation.URLComponents.percentEncodedQueryItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "percentEncodedQueryItems", set)
    )]
    pub fn set_percent_encoded_query_items(&mut self, value: Option<&[&UrlQueryItem]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLComponents.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

impl UrlComponents {
    /// `Foundation.URLComponents.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URLComponents.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}
