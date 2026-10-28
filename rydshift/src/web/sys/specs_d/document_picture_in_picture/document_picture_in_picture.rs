// What `document-picture-in-picture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `DocumentPictureInPicture`: [MDN](https://developer.mozilla.org/docs/Web/API/DocumentPictureInPicture).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPicture`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DocumentPictureInPicture"))]
pub struct DocumentPictureInPicture {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for DocumentPictureInPicture {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for DocumentPictureInPicture {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DocumentPictureInPicture {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DocumentPictureInPicture {}

impl Handle for DocumentPictureInPicture {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DocumentPictureInPicture {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DocumentPictureInPicture"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DocumentPictureInPicture {
    /// `DocumentPictureInPicture.requestWindow`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPicture.requestWindow`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestWindow", throws, promise)
    )]
    pub fn request_window(&self) -> Promised<Result<Window, JsError>> {
        match self.absent {}
    }

    /// `DocumentPictureInPicture.requestWindow`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPicture.requestWindow`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestWindow", throws, promise)
    )]
    pub fn request_window_with_options(
        &self,
        options: &DocumentPictureInPictureOptions,
    ) -> Promised<Result<Window, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `DocumentPictureInPicture.window`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPicture.window`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "window"))]
    pub fn window(&self) -> Window {
        match self.absent {}
    }

    /// `DocumentPictureInPicture.onenter`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPicture.enter_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onenter"))]
    pub fn onenter(&self) -> JsValue {
        match self.absent {}
    }

    /// `DocumentPictureInPicture.onenter`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPicture.enter_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onenter"))]
    pub fn set_onenter(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `DocumentPictureInPictureEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/DocumentPictureInPictureEvent).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPictureEvent`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "DocumentPictureInPictureEvent")
)]
pub struct DocumentPictureInPictureEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for DocumentPictureInPictureEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for DocumentPictureInPictureEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DocumentPictureInPictureEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DocumentPictureInPictureEvent {}

impl Handle for DocumentPictureInPictureEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DocumentPictureInPictureEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "DocumentPictureInPictureEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DocumentPictureInPictureEvent {
    /// `new DocumentPictureInPictureEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPictureEvent.DocumentPictureInPictureEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "DocumentPictureInPictureEvent")
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::DocumentPictureInPictureEvent,
        type_: &str,
        event_init_dict: &DocumentPictureInPictureEventInit,
    ) -> DocumentPictureInPictureEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `DocumentPictureInPictureEvent.window`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPictureEvent.window`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "window"))]
    pub fn window(&self) -> Window {
        match self.absent {}
    }
}

impl Window {
    /// `Window.documentPictureInPicture`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.documentPictureInPicture`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "documentPictureInPicture"))]
    pub fn document_picture_in_picture(
        &self,
        feature: crate::web::sys::features::WindowDocumentPictureInPicture,
    ) -> DocumentPictureInPicture {
        let _ = feature;
        match self.absent {}
    }
}
