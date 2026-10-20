// What `css-transitions` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `TransitionEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/TransitionEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "TransitionEvent"))]
pub struct TransitionEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for TransitionEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for TransitionEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TransitionEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TransitionEvent {}

impl Handle for TransitionEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TransitionEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TransitionEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TransitionEvent {
    /// `new TransitionEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "TransitionEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<TransitionEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new TransitionEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "TransitionEvent", throws))]
    pub fn new_with_transition_event_init_dict(
        scope: &Window,
        type_: &str,
        transition_event_init_dict: &TransitionEventInit,
    ) -> Result<TransitionEvent, JsError> {
        let _ = (type_, transition_event_init_dict);
        match scope.absent {}
    }

    /// `TransitionEvent.propertyName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "propertyName"))]
    pub fn property_name(&self) -> String {
        match self.absent {}
    }

    /// `TransitionEvent.elapsedTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "elapsedTime"))]
    pub fn elapsed_time(&self) -> f64 {
        match self.absent {}
    }

    /// `TransitionEvent.pseudoElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pseudoElement"))]
    pub fn pseudo_element(&self) -> String {
        match self.absent {}
    }
}

impl SvgElement {
    /// `SVGElement.ontransitionrun`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ontransitionrun"))]
    pub fn ontransitionrun(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.ontransitionrun`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ontransitionrun"))]
    pub fn set_ontransitionrun(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.ontransitionstart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ontransitionstart"))]
    pub fn ontransitionstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.ontransitionstart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ontransitionstart"))]
    pub fn set_ontransitionstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.ontransitionend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ontransitionend"))]
    pub fn ontransitionend(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.ontransitionend`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ontransitionend"))]
    pub fn set_ontransitionend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.ontransitioncancel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ontransitioncancel"))]
    pub fn ontransitioncancel(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.ontransitioncancel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ontransitioncancel"))]
    pub fn set_ontransitioncancel(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Document {
    /// `Document.ontransitionrun`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ontransitionrun"))]
    pub fn ontransitionrun(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.ontransitionrun`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ontransitionrun"))]
    pub fn set_ontransitionrun(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.ontransitionstart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ontransitionstart"))]
    pub fn ontransitionstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.ontransitionstart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ontransitionstart"))]
    pub fn set_ontransitionstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.ontransitionend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ontransitionend"))]
    pub fn ontransitionend(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.ontransitionend`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ontransitionend"))]
    pub fn set_ontransitionend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.ontransitioncancel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ontransitioncancel"))]
    pub fn ontransitioncancel(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.ontransitioncancel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ontransitioncancel"))]
    pub fn set_ontransitioncancel(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
