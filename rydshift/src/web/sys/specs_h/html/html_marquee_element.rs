// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLMarqueeElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLMarqueeElement).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLMarqueeElement"))]
pub struct HtmlMarqueeElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlMarqueeElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlMarqueeElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlMarqueeElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlMarqueeElement {}

impl Handle for HtmlMarqueeElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlMarqueeElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLMarqueeElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlMarqueeElement {
    /// `HTMLMarqueeElement.behavior`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.behavior`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "behavior"))]
    pub fn behavior(
        &self,
        feature: crate::web::sys::features::HtmlMarqueeElementBehavior,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMarqueeElement.behavior`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.behavior`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "behavior"))]
    pub fn set_behavior(
        &self,
        feature: crate::web::sys::features::HtmlMarqueeElementBehavior,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMarqueeElement.bgColor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.bgColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bgColor"))]
    pub fn bg_color(
        &self,
        feature: crate::web::sys::features::HtmlMarqueeElementBgColor,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMarqueeElement.bgColor`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.bgColor`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "bgColor"))]
    pub fn set_bg_color(
        &self,
        feature: crate::web::sys::features::HtmlMarqueeElementBgColor,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMarqueeElement.direction`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.direction`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "direction"))]
    pub fn direction(
        &self,
        feature: crate::web::sys::features::HtmlMarqueeElementDirection,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMarqueeElement.direction`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.direction`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "direction"))]
    pub fn set_direction(
        &self,
        feature: crate::web::sys::features::HtmlMarqueeElementDirection,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMarqueeElement.height`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self, feature: crate::web::sys::features::HtmlMarqueeElementHeight) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMarqueeElement.height`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "height"))]
    pub fn set_height(
        &self,
        feature: crate::web::sys::features::HtmlMarqueeElementHeight,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMarqueeElement.hspace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.hspace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hspace"))]
    pub fn hspace(&self, feature: crate::web::sys::features::HtmlMarqueeElementHspace) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMarqueeElement.hspace`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.hspace`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hspace"))]
    pub fn set_hspace(
        &self,
        feature: crate::web::sys::features::HtmlMarqueeElementHspace,
        value: u32,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
