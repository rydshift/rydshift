// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl AbortSignal {
    /// `AbortSignal.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(static_method = "AbortSignal.abort"))]
    pub fn abort(scope: &Global) -> AbortSignal {
        match scope.absent {}
    }

    /// `AbortSignal.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(static_method = "AbortSignal.abort"))]
    pub fn abort_with_reason(scope: &Global, reason: &JsValue) -> AbortSignal {
        let _ = reason;
        match scope.absent {}
    }

    /// `AbortSignal.timeout`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AbortSignal.timeout_static`).
    #[cfg_attr(rydshift, rydshift::host(static_method = "AbortSignal.timeout"))]
    pub fn timeout(
        scope: &Global,
        feature: crate::features::AbortSignalTimeout,
        milliseconds: u64,
    ) -> AbortSignal {
        let _ = (feature, milliseconds);
        match scope.absent {}
    }

    /// `AbortSignal.any`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(static_method = "AbortSignal.any"))]
    pub fn any(scope: &Global, signals: &[AbortSignal]) -> AbortSignal {
        let _ = signals;
        match scope.absent {}
    }

    /// `AbortSignal.aborted`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "aborted"))]
    pub fn aborted(&self) -> bool {
        match self.absent {}
    }

    /// `AbortSignal.reason`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "reason"))]
    pub fn reason(&self) -> JsValue {
        match self.absent {}
    }

    /// `AbortSignal.throwIfAborted`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "throwIfAborted"))]
    pub fn throw_if_aborted(&self) {
        match self.absent {}
    }

    /// `AbortSignal.onabort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onabort"))]
    pub fn onabort(&self) -> JsValue {
        match self.absent {}
    }

    /// `AbortSignal.onabort`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onabort"))]
    pub fn set_onabort(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `NodeList`: [MDN](https://developer.mozilla.org/docs/Web/API/NodeList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "NodeList"))]
pub struct NodeList {
    pub(in crate::sys) absent: Absent,
}

impl Clone for NodeList {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NodeList {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NodeList {}

impl Handle for NodeList {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NodeList {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "NodeList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NodeList {
    /// `NodeList.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "item"))]
    pub fn item(&self, index: u32) -> Option<Node> {
        let _ = index;
        match self.absent {}
    }

    /// `NodeList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `NodeList.values`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "values"))]
    pub fn values(&self) -> Vec<Node> {
        match self.absent {}
    }
}

/// `HTMLCollection`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLCollection).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLCollection"))]
pub struct HtmlCollection {
    pub(in crate::sys) absent: Absent,
}

impl Clone for HtmlCollection {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlCollection {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlCollection {}

impl Handle for HtmlCollection {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlCollection {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLCollection"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlCollection {
    /// `HTMLCollection.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLCollection.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "item"))]
    pub fn item(&self, index: u32) -> Option<Element> {
        let _ = index;
        match self.absent {}
    }

    /// `HTMLCollection.namedItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "namedItem"))]
    pub fn named_item(&self, name: &str) -> Option<Element> {
        let _ = name;
        match self.absent {}
    }
}
