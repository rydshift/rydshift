// What `cssom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSStyleDeclaration`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSStyleDeclaration).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "CSSStyleDeclaration"))]
pub struct CssStyleDeclaration {
    pub(in crate::sys) absent: Absent,
}

impl Clone for CssStyleDeclaration {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssStyleDeclaration {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssStyleDeclaration {}

impl Handle for CssStyleDeclaration {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssStyleDeclaration {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSStyleDeclaration"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssStyleDeclaration {
    /// `CSSStyleDeclaration.cssText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "cssText"))]
    pub fn css_text(&self) -> String {
        match self.absent {}
    }

    /// `CSSStyleDeclaration.cssText`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "cssText"))]
    pub fn set_css_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSStyleDeclaration.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `CSSStyleDeclaration.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "item"))]
    pub fn item(&self, index: u32) -> String {
        let _ = index;
        match self.absent {}
    }

    /// `CSSStyleDeclaration.getPropertyValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getPropertyValue"))]
    pub fn get_property_value(&self, property: &str) -> String {
        let _ = property;
        match self.absent {}
    }

    /// `CSSStyleDeclaration.getPropertyPriority`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getPropertyPriority"))]
    pub fn get_property_priority(&self, property: &str) -> String {
        let _ = property;
        match self.absent {}
    }

    /// `CSSStyleDeclaration.setProperty`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setProperty", throws))]
    pub fn set_property(
        &self,
        property: &str,
        value: &str,
    ) -> Result<(), NoModificationAllowedError> {
        let _ = (property, value);
        match self.absent {}
    }

    /// `CSSStyleDeclaration.setProperty`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setProperty", throws))]
    pub fn set_property_with_priority(
        &self,
        property: &str,
        value: &str,
        priority: &str,
    ) -> Result<(), NoModificationAllowedError> {
        let _ = (property, value, priority);
        match self.absent {}
    }

    /// `CSSStyleDeclaration.removeProperty`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "removeProperty", throws))]
    pub fn remove_property(&self, property: &str) -> Result<String, NoModificationAllowedError> {
        let _ = property;
        match self.absent {}
    }

    /// `CSSStyleDeclaration.parentRule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "parentRule"))]
    pub fn parent_rule(&self) -> Option<CssRule> {
        match self.absent {}
    }
}

/// `CSSStyleProperties`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSStyleProperties).
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleProperties`).
#[cfg_attr(rydshift, rydshift::host(interface = "CSSStyleProperties"))]
pub struct CssStyleProperties {
    pub(in crate::sys) parent: CssStyleDeclaration,
}

impl std::ops::Deref for CssStyleProperties {
    type Target = CssStyleDeclaration;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &CssStyleDeclaration {
        &self.parent
    }
}

impl Clone for CssStyleProperties {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssStyleProperties {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssStyleProperties {}

impl Handle for CssStyleProperties {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssStyleProperties {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSStyleProperties"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssStyleProperties {
    /// `CSSStyleProperties.cssFloat`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleProperties.cssFloat`).
    #[cfg_attr(rydshift, rydshift::host(getter = "cssFloat"))]
    pub fn css_float(&self) -> String {
        match self.absent {}
    }

    /// `CSSStyleProperties.cssFloat`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleProperties.cssFloat`).
    #[cfg_attr(rydshift, rydshift::host(setter = "cssFloat"))]
    pub fn set_css_float(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl SvgElement {
    /// `SVGElement.style`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "style"))]
    pub fn style(&self) -> CssStyleDeclaration {
        match self.absent {}
    }
}
