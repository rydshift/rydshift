// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SubmitEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/SubmitEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SubmitEvent"))]
pub struct SubmitEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for SubmitEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for SubmitEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SubmitEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SubmitEvent {}

impl Handle for SubmitEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SubmitEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SubmitEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SubmitEvent {
    /// `new SubmitEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "SubmitEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<SubmitEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new SubmitEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "SubmitEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &SubmitEventInit,
    ) -> Result<SubmitEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `SubmitEvent.submitter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "submitter"))]
    pub fn submitter(&self) -> Option<HtmlElement> {
        match self.absent {}
    }
}

/// `FormDataEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/FormDataEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FormDataEvent"))]
pub struct FormDataEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for FormDataEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for FormDataEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FormDataEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FormDataEvent {}

impl Handle for FormDataEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FormDataEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FormDataEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FormDataEvent {
    /// `new FormDataEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "FormDataEvent"))]
    pub fn new(scope: &Window, type_: &str, event_init_dict: &FormDataEventInit) -> FormDataEvent {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `FormDataEvent.formData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "formData"))]
    pub fn form_data(&self) -> FormData {
        match self.absent {}
    }
}

/// `HTMLDetailsElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLDetailsElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLDetailsElement"))]
pub struct HtmlDetailsElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlDetailsElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlDetailsElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlDetailsElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlDetailsElement {}

impl Handle for HtmlDetailsElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlDetailsElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLDetailsElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
