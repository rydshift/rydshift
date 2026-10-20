// What `event-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl EventCounts {
    /// `EventCounts.size`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EventCounts.size`).
    #[cfg_attr(rydshift, rydshift::host(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `EventCounts.get`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EventCounts.get`).
    #[cfg_attr(rydshift, rydshift::host(method = "get"))]
    pub fn get(&self, key: &str) -> Option<u64> {
        let _ = key;
        match self.absent {}
    }

    /// `EventCounts.has`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EventCounts.has`).
    #[cfg_attr(rydshift, rydshift::host(method = "has"))]
    pub fn has(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `EventCounts.entries`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EventCounts.entries`).
    #[cfg_attr(rydshift, rydshift::host(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, u64)> {
        match self.absent {}
    }

    /// `EventCounts.keys`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EventCounts.keys`).
    #[cfg_attr(rydshift, rydshift::host(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `EventCounts.values`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EventCounts.values`).
    #[cfg_attr(rydshift, rydshift::host(method = "values"))]
    pub fn values(&self) -> Vec<u64> {
        match self.absent {}
    }
}
