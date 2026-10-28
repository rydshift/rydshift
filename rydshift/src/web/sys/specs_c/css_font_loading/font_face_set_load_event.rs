// What `css-font-loading` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `FontFaceSetLoadEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/FontFaceSetLoadEvent).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSetLoadEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FontFaceSetLoadEvent"))]
pub struct FontFaceSetLoadEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for FontFaceSetLoadEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for FontFaceSetLoadEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FontFaceSetLoadEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FontFaceSetLoadEvent {}

impl Handle for FontFaceSetLoadEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FontFaceSetLoadEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FontFaceSetLoadEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FontFaceSetLoadEvent {
    /// `new FontFaceSetLoadEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSetLoadEvent.FontFaceSetLoadEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "FontFaceSetLoadEvent", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::FontFaceSetLoadEvent,
        type_: &str,
    ) -> Result<FontFaceSetLoadEvent, JsError> {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new FontFaceSetLoadEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSetLoadEvent.FontFaceSetLoadEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "FontFaceSetLoadEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Global,
        feature: crate::web::sys::features::FontFaceSetLoadEvent,
        type_: &str,
        event_init_dict: &FontFaceSetLoadEventInit,
    ) -> Result<FontFaceSetLoadEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `FontFaceSetLoadEvent.fontfaces`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSetLoadEvent.fontfaces`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontfaces"))]
    pub fn fontfaces(&self) -> Vec<FontFace> {
        match self.absent {}
    }
}

/// `FontFaceSet`: [MDN](https://developer.mozilla.org/docs/Web/API/FontFaceSet).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FontFaceSet"))]
pub struct FontFaceSet {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for FontFaceSet {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for FontFaceSet {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FontFaceSet {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FontFaceSet {}

impl Handle for FontFaceSet {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FontFaceSet {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FontFaceSet"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
