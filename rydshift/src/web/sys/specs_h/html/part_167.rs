// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Worklet {
    /// `Worklet.addModule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addModule", throws, promise))]
    pub fn add_module(&self, module_url: &str) -> Promised<Result<(), JsError>> {
        let _ = module_url;
        match self.absent {}
    }

    /// `Worklet.addModule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addModule", throws, promise))]
    pub fn add_module_with_options(
        &self,
        module_url: &str,
        options: &WorkletOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (module_url, options);
        match self.absent {}
    }
}

/// `Storage`: [MDN](https://developer.mozilla.org/docs/Web/API/Storage).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Storage"))]
pub struct Storage {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Storage {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Storage {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Storage {}

impl Handle for Storage {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Storage {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Storage"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Storage {
    /// `Storage.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length", throws))]
    pub fn length(&self) -> Result<u32, JsError> {
        match self.absent {}
    }

    /// `Storage.key`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "key"))]
    pub fn key(&self, index: u32) -> Option<String> {
        let _ = index;
        match self.absent {}
    }

    /// `Storage.getItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getItem"))]
    pub fn get_item(&self, key: &str) -> Option<String> {
        let _ = key;
        match self.absent {}
    }

    /// `Storage.setItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setItem", throws))]
    pub fn set_item(&self, key: &str, value: &str) -> Result<(), QuotaExceededErrorException> {
        let _ = (key, value);
        match self.absent {}
    }

    /// `Storage.removeItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeItem"))]
    pub fn remove_item(&self, key: &str) {
        let _ = key;
        match self.absent {}
    }

    /// `Storage.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear"))]
    pub fn clear(&self) {
        match self.absent {}
    }
}

/// `StorageEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/StorageEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "StorageEvent"))]
pub struct StorageEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for StorageEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for StorageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StorageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StorageEvent {}

impl Handle for StorageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StorageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "StorageEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// The arguments of `StorageEvent::init_storage_event_with_bubbles_and_cancelable_and_key_and_old_value_and_new_value`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct StorageEventInitStorageEventArguments<'a> {
    pub type_: &'a str,
    pub bubbles: bool,
    pub cancelable: bool,
    pub key: Option<&'a str>,
    pub old_value: Option<&'a str>,
    pub new_value: Option<&'a str>,
}

/// The arguments of `StorageEvent::init_storage_event_with_bubbles_and_cancelable_and_key_and_old_value_and_new_value_and_url`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct StorageEventInitStorageEventUrlArguments<'a> {
    pub type_: &'a str,
    pub bubbles: bool,
    pub cancelable: bool,
    pub key: Option<&'a str>,
    pub old_value: Option<&'a str>,
    pub new_value: Option<&'a str>,
    pub url: &'a str,
}

/// The arguments of `StorageEvent::init_storage_event_with_bubbles_and_cancelable_and_key_and_old_value_and_new_value_and_url_and_storage_area`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct StorageEventInitStorageEventUrlStorageAreaArguments<'a> {
    pub type_: &'a str,
    pub bubbles: bool,
    pub cancelable: bool,
    pub key: Option<&'a str>,
    pub old_value: Option<&'a str>,
    pub new_value: Option<&'a str>,
    pub url: &'a str,
    pub storage_area: Option<&'a Storage>,
}
