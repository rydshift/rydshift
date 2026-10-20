// What `url` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl UrlSearchParams {
    /// `URLSearchParams.set`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "set"))]
    pub fn set(&self, name: &str, value: &str) {
        let _ = (name, value);
        match self.absent {}
    }

    /// `URLSearchParams.sort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "sort"))]
    pub fn sort(&self) {
        match self.absent {}
    }

    /// `URLSearchParams.entries`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, String)> {
        match self.absent {}
    }

    /// `URLSearchParams.keys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `URLSearchParams.values`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "values"))]
    pub fn values(&self) -> Vec<String> {
        match self.absent {}
    }
}
