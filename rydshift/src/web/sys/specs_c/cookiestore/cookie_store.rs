// What `cookiestore` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CookieStore`: [MDN](https://developer.mozilla.org/docs/Web/API/CookieStore).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CookieStore"))]
pub struct CookieStore {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for CookieStore {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for CookieStore {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CookieStore {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CookieStore {}

impl Handle for CookieStore {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CookieStore {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CookieStore"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CookieStore {
    /// `CookieStore.get`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore.get`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get", throws, promise))]
    pub fn get_with_str(&self, name: &str) -> Promised<Result<Option<CookieListItem>, JsError>> {
        let _ = name;
        match self.absent {}
    }

    /// `CookieStore.get`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore.get`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get", throws, promise))]
    pub fn get(&self) -> Promised<Result<Option<CookieListItem>, JsError>> {
        match self.absent {}
    }

    /// `CookieStore.get`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore.get`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get", throws, promise))]
    pub fn get_with_cookie_store_get_options(
        &self,
        options: &CookieStoreGetOptions,
    ) -> Promised<Result<Option<CookieListItem>, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `CookieStore.getAll`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore.getAll`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAll", throws, promise))]
    pub fn get_all_with_str(&self, name: &str) -> Promised<Result<Vec<CookieListItem>, JsError>> {
        let _ = name;
        match self.absent {}
    }

    /// `CookieStore.getAll`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore.getAll`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAll", throws, promise))]
    pub fn get_all(&self) -> Promised<Result<Vec<CookieListItem>, JsError>> {
        match self.absent {}
    }

    /// `CookieStore.getAll`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore.getAll`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAll", throws, promise))]
    pub fn get_all_with_cookie_store_get_options(
        &self,
        options: &CookieStoreGetOptions,
    ) -> Promised<Result<Vec<CookieListItem>, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `CookieStore.set`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore.set`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "set", throws, promise))]
    pub fn set_with_str_and_str(&self, name: &str, value: &str) -> Promised<Result<(), JsError>> {
        let _ = (name, value);
        match self.absent {}
    }

    /// `CookieStore.set`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore.set`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "set", throws, promise))]
    pub fn set_with_cookie_init(&self, options: &CookieInit) -> Promised<Result<(), JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `CookieStore.delete`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore.delete`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete", throws, promise))]
    pub fn delete_with_str(&self, name: &str) -> Promised<Result<(), JsError>> {
        let _ = name;
        match self.absent {}
    }

    /// `CookieStore.delete`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore.delete`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete", throws, promise))]
    pub fn delete_with_cookie_store_delete_options(
        &self,
        options: &CookieStoreDeleteOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = options;
        match self.absent {}
    }
}

impl CookieStore {
    /// `CookieStore.onchange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onchange"))]
    pub fn onchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `CookieStore.onchange`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onchange"))]
    pub fn set_onchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
