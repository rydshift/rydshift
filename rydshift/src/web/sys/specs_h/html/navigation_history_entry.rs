// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `NavigationHistoryEntry`: [MDN](https://developer.mozilla.org/docs/Web/API/NavigationHistoryEntry).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationHistoryEntry`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NavigationHistoryEntry"))]
pub struct NavigationHistoryEntry {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for NavigationHistoryEntry {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for NavigationHistoryEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NavigationHistoryEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NavigationHistoryEntry {}

impl Handle for NavigationHistoryEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NavigationHistoryEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NavigationHistoryEntry"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NavigationHistoryEntry {
    /// `NavigationHistoryEntry.url`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationHistoryEntry.url`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self) -> Option<String> {
        match self.absent {}
    }

    /// `NavigationHistoryEntry.key`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationHistoryEntry.key`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "key"))]
    pub fn key(&self) -> String {
        match self.absent {}
    }

    /// `NavigationHistoryEntry.id`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationHistoryEntry.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `NavigationHistoryEntry.index`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationHistoryEntry.index`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "index"))]
    pub fn index(&self) -> i64 {
        match self.absent {}
    }

    /// `NavigationHistoryEntry.sameDocument`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationHistoryEntry.sameDocument`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sameDocument"))]
    pub fn same_document(&self) -> bool {
        match self.absent {}
    }

    /// `NavigationHistoryEntry.getState`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationHistoryEntry.getState`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getState"))]
    pub fn get_state(&self) -> JsValue {
        match self.absent {}
    }

    /// `NavigationHistoryEntry.ondispose`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationHistoryEntry.dispose_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondispose"))]
    pub fn ondispose(&self) -> JsValue {
        match self.absent {}
    }

    /// `NavigationHistoryEntry.ondispose`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationHistoryEntry.dispose_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondispose"))]
    pub fn set_ondispose(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `NavigationTransition`: [MDN](https://developer.mozilla.org/docs/Web/API/NavigationTransition).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationTransition`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NavigationTransition"))]
pub struct NavigationTransition {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NavigationTransition {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NavigationTransition {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NavigationTransition {}

impl Handle for NavigationTransition {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NavigationTransition {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NavigationTransition"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
