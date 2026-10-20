// What `content-index` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ContentIndex`: [MDN](https://developer.mozilla.org/docs/Web/API/ContentIndex).
/// Shipped by Blink, not by every engine (browser-compat-data `api.ContentIndex`).
#[cfg_attr(rydshift, rydshift::host(interface = "ContentIndex"))]
pub struct ContentIndex {
    pub(in crate::sys) absent: Absent,
}

impl Clone for ContentIndex {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ContentIndex {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ContentIndex {}

impl Handle for ContentIndex {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ContentIndex {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ContentIndex"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ContentIndex {
    /// `ContentIndex.add`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContentIndex.add`).
    #[cfg_attr(rydshift, rydshift::host(method = "add", throws, promise))]
    pub fn add(&self, description: &ContentDescription) -> Promised<Result<(), JsError>> {
        let _ = description;
        match self.absent {}
    }

    /// `ContentIndex.delete`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContentIndex.delete`).
    #[cfg_attr(rydshift, rydshift::host(method = "delete", promise))]
    pub fn delete(&self, id: &str) -> Promised<()> {
        let _ = id;
        match self.absent {}
    }

    /// `ContentIndex.getAll`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContentIndex.getAll`).
    #[cfg_attr(rydshift, rydshift::host(method = "getAll", promise))]
    pub fn get_all(&self) -> Promised<Vec<ContentDescription>> {
        match self.absent {}
    }
}

/// `ContentIndexEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/ContentIndexEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.ContentIndexEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "ContentIndexEvent"))]
pub struct ContentIndexEvent {
    pub(in crate::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for ContentIndexEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for ContentIndexEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ContentIndexEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ContentIndexEvent {}

impl Handle for ContentIndexEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ContentIndexEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ContentIndexEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ContentIndexEvent {
    /// `new ContentIndexEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContentIndexEvent.ContentIndexEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "ContentIndexEvent"))]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::features::ContentIndexEvent,
        type_: &str,
        init: &ContentIndexEventInit,
    ) -> ContentIndexEvent {
        let _ = (feature, type_, init);
        match scope.absent {}
    }

    /// `ContentIndexEvent.id`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ContentIndexEvent.id`).
    #[cfg_attr(rydshift, rydshift::host(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }
}

impl ServiceWorkerRegistration {
    /// `ServiceWorkerRegistration.index`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.index`).
    #[cfg_attr(rydshift, rydshift::host(getter = "index"))]
    pub fn index(&self, feature: crate::features::ServiceWorkerRegistrationIndex) -> ContentIndex {
        let _ = feature;
        match self.absent {}
    }
}

impl ServiceWorkerGlobalScope {
    /// `ServiceWorkerGlobalScope.oncontentdelete`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.contentdelete_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "oncontentdelete"))]
    pub fn oncontentdelete(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOncontentdelete,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.oncontentdelete`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.contentdelete_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "oncontentdelete"))]
    pub fn set_oncontentdelete(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOncontentdelete,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `ContentDescription`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct ContentDescription {
    #[cfg_attr(rydshift, rydshift::host(member = "id"))]
    pub id: String,
    #[cfg_attr(rydshift, rydshift::host(member = "title"))]
    pub title: String,
    #[cfg_attr(rydshift, rydshift::host(member = "description"))]
    pub description: String,
    #[cfg_attr(rydshift, rydshift::host(member = "category"))]
    pub category: Option<ContentCategory>,
    #[cfg_attr(rydshift, rydshift::host(member = "icons"))]
    pub icons: Option<Vec<ImageResource>>,
    #[cfg_attr(rydshift, rydshift::host(member = "url"))]
    pub url: String,
}

/// The dictionary `ContentIndexEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct ContentIndexEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "id"))]
    pub id: String,
}
