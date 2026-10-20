// What `css-view-transitions` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ViewTransitionTypeSet`: [MDN](https://developer.mozilla.org/docs/Web/API/ViewTransitionTypeSet).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet`).
#[cfg_attr(rydshift, rydshift::host(interface = "ViewTransitionTypeSet"))]
pub struct ViewTransitionTypeSet {
    pub(in crate::sys) absent: Absent,
}

impl Clone for ViewTransitionTypeSet {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ViewTransitionTypeSet {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ViewTransitionTypeSet {}

impl Handle for ViewTransitionTypeSet {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ViewTransitionTypeSet {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ViewTransitionTypeSet"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ViewTransitionTypeSet {
    /// `ViewTransitionTypeSet.size`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet.size`).
    #[cfg_attr(rydshift, rydshift::host(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `ViewTransitionTypeSet.has`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet.has`).
    #[cfg_attr(rydshift, rydshift::host(method = "has"))]
    pub fn has(&self, value: &str) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `ViewTransitionTypeSet.values`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet.values`).
    #[cfg_attr(rydshift, rydshift::host(method = "values"))]
    pub fn values(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `ViewTransitionTypeSet.add`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet.add`).
    #[cfg_attr(rydshift, rydshift::host(method = "add"))]
    pub fn add(&self, value: &str) -> ViewTransitionTypeSet {
        let _ = value;
        match self.absent {}
    }

    /// `ViewTransitionTypeSet.delete`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet.delete`).
    #[cfg_attr(rydshift, rydshift::host(method = "delete"))]
    pub fn delete(&self, value: &str) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `ViewTransitionTypeSet.clear`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet.clear`).
    #[cfg_attr(rydshift, rydshift::host(method = "clear"))]
    pub fn clear(&self) {
        match self.absent {}
    }
}

/// `CSSViewTransitionRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSViewTransitionRule).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSViewTransitionRule`).
#[cfg_attr(rydshift, rydshift::host(interface = "CSSViewTransitionRule"))]
pub struct CssViewTransitionRule {
    pub(in crate::sys) parent: CssRule,
}

impl std::ops::Deref for CssViewTransitionRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssViewTransitionRule {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssViewTransitionRule {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssViewTransitionRule {}

impl Handle for CssViewTransitionRule {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssViewTransitionRule {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSViewTransitionRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssViewTransitionRule {
    /// `CSSViewTransitionRule.navigation`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSViewTransitionRule.navigation`).
    #[cfg_attr(rydshift, rydshift::host(getter = "navigation"))]
    pub fn navigation(&self) -> String {
        match self.absent {}
    }

    /// `CSSViewTransitionRule.types`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSViewTransitionRule.types`).
    #[cfg_attr(rydshift, rydshift::host(getter = "types"))]
    pub fn types(&self) -> Vec<String> {
        match self.absent {}
    }
}

/// The dictionary `StartViewTransitionOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct StartViewTransitionOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "update"))]
    pub update: Option<Option<JsFunction>>,
    #[cfg_attr(rydshift, rydshift::host(member = "types"))]
    pub types: Option<Option<Vec<String>>>,
}
