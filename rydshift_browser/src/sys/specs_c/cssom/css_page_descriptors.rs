// What `cssom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSPageDescriptors`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSPageDescriptors).
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors`).
#[cfg_attr(rydshift, rydshift::host(interface = "CSSPageDescriptors"))]
pub struct CssPageDescriptors {
    pub(in crate::sys) parent: CssStyleDeclaration,
}

impl std::ops::Deref for CssPageDescriptors {
    type Target = CssStyleDeclaration;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &CssStyleDeclaration {
        &self.parent
    }
}

impl Clone for CssPageDescriptors {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssPageDescriptors {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssPageDescriptors {}

impl Handle for CssPageDescriptors {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssPageDescriptors {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSPageDescriptors"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssPageDescriptors {
    /// `CSSPageDescriptors.margin`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors.margin`).
    #[cfg_attr(rydshift, rydshift::host(getter = "margin"))]
    pub fn margin(&self) -> String {
        match self.absent {}
    }

    /// `CSSPageDescriptors.margin`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors.margin`).
    #[cfg_attr(rydshift, rydshift::host(setter = "margin"))]
    pub fn set_margin(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPageDescriptors.marginTop`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors.marginTop`).
    #[cfg_attr(rydshift, rydshift::host(getter = "marginTop"))]
    pub fn margin_top(&self) -> String {
        match self.absent {}
    }

    /// `CSSPageDescriptors.marginTop`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors.marginTop`).
    #[cfg_attr(rydshift, rydshift::host(setter = "marginTop"))]
    pub fn set_margin_top(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPageDescriptors.marginRight`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors.marginRight`).
    #[cfg_attr(rydshift, rydshift::host(getter = "marginRight"))]
    pub fn margin_right(&self) -> String {
        match self.absent {}
    }

    /// `CSSPageDescriptors.marginRight`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors.marginRight`).
    #[cfg_attr(rydshift, rydshift::host(setter = "marginRight"))]
    pub fn set_margin_right(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPageDescriptors.marginBottom`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors.marginBottom`).
    #[cfg_attr(rydshift, rydshift::host(getter = "marginBottom"))]
    pub fn margin_bottom(&self) -> String {
        match self.absent {}
    }

    /// `CSSPageDescriptors.marginBottom`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors.marginBottom`).
    #[cfg_attr(rydshift, rydshift::host(setter = "marginBottom"))]
    pub fn set_margin_bottom(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPageDescriptors.marginLeft`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors.marginLeft`).
    #[cfg_attr(rydshift, rydshift::host(getter = "marginLeft"))]
    pub fn margin_left(&self) -> String {
        match self.absent {}
    }

    /// `CSSPageDescriptors.marginLeft`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors.marginLeft`).
    #[cfg_attr(rydshift, rydshift::host(setter = "marginLeft"))]
    pub fn set_margin_left(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl CssPageDescriptors {
    /// `CSSPageDescriptors.size`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors.size`).
    #[cfg_attr(rydshift, rydshift::host(getter = "size"))]
    pub fn size(&self) -> String {
        match self.absent {}
    }

    /// `CSSPageDescriptors.size`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors.size`).
    #[cfg_attr(rydshift, rydshift::host(setter = "size"))]
    pub fn set_size(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPageDescriptors.pageOrientation`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSPageDescriptors.pageOrientation`).
    #[cfg_attr(rydshift, rydshift::host(getter = "pageOrientation"))]
    pub fn page_orientation(
        &self,
        feature: crate::features::CssPageDescriptorsPageOrientation,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSPageDescriptors.pageOrientation`, written.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSPageDescriptors.pageOrientation`).
    #[cfg_attr(rydshift, rydshift::host(setter = "pageOrientation"))]
    pub fn set_page_orientation(
        &self,
        feature: crate::features::CssPageDescriptorsPageOrientation,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
