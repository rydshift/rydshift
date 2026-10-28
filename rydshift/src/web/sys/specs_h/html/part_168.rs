// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl StorageEvent {
    /// `new StorageEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "StorageEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<StorageEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new StorageEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "StorageEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &StorageEventInit,
    ) -> Result<StorageEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `StorageEvent.key`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "key"))]
    pub fn key(&self) -> Option<String> {
        match self.absent {}
    }

    /// `StorageEvent.oldValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oldValue"))]
    pub fn old_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// `StorageEvent.newValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "newValue"))]
    pub fn new_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// `StorageEvent.url`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self) -> String {
        match self.absent {}
    }

    /// `StorageEvent.storageArea`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "storageArea"))]
    pub fn storage_area(&self) -> Option<Storage> {
        match self.absent {}
    }

    /// `StorageEvent.initStorageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.StorageEvent.initStorageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initStorageEvent"))]
    pub fn init_storage_event(
        &self,
        feature: crate::web::sys::features::StorageEventInitStorageEvent,
        type_: &str,
    ) {
        let _ = (feature, type_);
        match self.absent {}
    }

    /// `StorageEvent.initStorageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.StorageEvent.initStorageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initStorageEvent"))]
    pub fn init_storage_event_with_bubbles(
        &self,
        feature: crate::web::sys::features::StorageEventInitStorageEvent,
        type_: &str,
        bubbles: bool,
    ) {
        let _ = (feature, type_, bubbles);
        match self.absent {}
    }

    /// `StorageEvent.initStorageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.StorageEvent.initStorageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initStorageEvent"))]
    pub fn init_storage_event_with_bubbles_and_cancelable(
        &self,
        feature: crate::web::sys::features::StorageEventInitStorageEvent,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
    ) {
        let _ = (feature, type_, bubbles, cancelable);
        match self.absent {}
    }
}

impl StorageEvent {
    /// `StorageEvent.initStorageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.StorageEvent.initStorageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initStorageEvent"))]
    pub fn init_storage_event_with_bubbles_and_cancelable_and_key(
        &self,
        feature: crate::web::sys::features::StorageEventInitStorageEvent,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
        key: Option<&str>,
    ) {
        let _ = (feature, type_, bubbles, cancelable, key);
        match self.absent {}
    }

    /// `StorageEvent.initStorageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.StorageEvent.initStorageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initStorageEvent"))]
    pub fn init_storage_event_with_bubbles_and_cancelable_and_key_and_old_value(
        &self,
        feature: crate::web::sys::features::StorageEventInitStorageEvent,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
        key: Option<&str>,
        old_value: Option<&str>,
    ) {
        let _ = (feature, type_, bubbles, cancelable, key, old_value);
        match self.absent {}
    }

    /// `StorageEvent.initStorageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.StorageEvent.initStorageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initStorageEvent"))]
    pub fn init_storage_event_with_bubbles_and_cancelable_and_key_and_old_value_and_new_value(
        &self,
        feature: crate::web::sys::features::StorageEventInitStorageEvent,
        arguments: StorageEventInitStorageEventArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `StorageEvent.initStorageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.StorageEvent.initStorageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initStorageEvent"))]
    pub fn init_storage_event_with_bubbles_and_cancelable_and_key_and_old_value_and_new_value_and_url(
        &self,
        feature: crate::web::sys::features::StorageEventInitStorageEvent,
        arguments: StorageEventInitStorageEventUrlArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `StorageEvent.initStorageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.StorageEvent.initStorageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initStorageEvent"))]
    pub fn init_storage_event_with_bubbles_and_cancelable_and_key_and_old_value_and_new_value_and_url_and_storage_area(
        &self,
        feature: crate::web::sys::features::StorageEventInitStorageEvent,
        arguments: StorageEventInitStorageEventUrlStorageAreaArguments<'_>,
    ) {
        let _ = (feature, arguments);
        match self.absent {}
    }
}
