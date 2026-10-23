// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlAnchorElement {
    /// `HTMLAnchorElement.referrerPolicy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "referrerPolicy"))]
    pub fn set_referrer_policy(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.coords`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.coords`).
    #[cfg_attr(rydshift, rydshift::host(getter = "coords"))]
    pub fn coords(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.coords`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.coords`).
    #[cfg_attr(rydshift, rydshift::host(setter = "coords"))]
    pub fn set_coords(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.charset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.charset`).
    #[cfg_attr(rydshift, rydshift::host(getter = "charset"))]
    pub fn charset(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.charset`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.charset`).
    #[cfg_attr(rydshift, rydshift::host(setter = "charset"))]
    pub fn set_charset(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.name`).
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.name`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.name`).
    #[cfg_attr(rydshift, rydshift::host(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.rev`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.rev`).
    #[cfg_attr(rydshift, rydshift::host(getter = "rev"))]
    pub fn rev(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.rev`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.rev`).
    #[cfg_attr(rydshift, rydshift::host(setter = "rev"))]
    pub fn set_rev(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.shape`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.shape`).
    #[cfg_attr(rydshift, rydshift::host(getter = "shape"))]
    pub fn shape(&self) -> String {
        match self.absent {}
    }
}

impl HtmlAnchorElement {
    /// `HTMLAnchorElement.shape`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.shape`).
    #[cfg_attr(rydshift, rydshift::host(setter = "shape"))]
    pub fn set_shape(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.origin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "origin"))]
    pub fn origin(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.protocol`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "protocol"))]
    pub fn protocol(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.protocol`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "protocol"))]
    pub fn set_protocol(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.username`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "username"))]
    pub fn username(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.username`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "username"))]
    pub fn set_username(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.password`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "password"))]
    pub fn password(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.password`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "password"))]
    pub fn set_password(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLAnchorElement.host`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "host"))]
    pub fn host(&self) -> String {
        match self.absent {}
    }

    /// `HTMLAnchorElement.host`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "host"))]
    pub fn set_host(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
