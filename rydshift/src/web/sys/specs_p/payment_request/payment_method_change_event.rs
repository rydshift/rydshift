// What `payment-request` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PaymentMethodChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PaymentMethodChangeEvent).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PaymentMethodChangeEvent"))]
pub struct PaymentMethodChangeEvent {
    pub(in crate::web::sys) parent: PaymentRequestUpdateEvent,
}

impl std::ops::Deref for PaymentMethodChangeEvent {
    type Target = PaymentRequestUpdateEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PaymentRequestUpdateEvent {
        &self.parent
    }
}

impl Clone for PaymentMethodChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PaymentMethodChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PaymentMethodChangeEvent {}

impl Handle for PaymentMethodChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PaymentMethodChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PaymentMethodChangeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PaymentMethodChangeEvent {
    /// `new PaymentMethodChangeEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent.PaymentMethodChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PaymentMethodChangeEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::PaymentMethodChangeEvent,
        type_: &str,
    ) -> Result<PaymentMethodChangeEvent, JsError> {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new PaymentMethodChangeEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent.PaymentMethodChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PaymentMethodChangeEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::web::sys::features::PaymentMethodChangeEvent,
        type_: &str,
        event_init_dict: &PaymentMethodChangeEventInit,
    ) -> Result<PaymentMethodChangeEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `PaymentMethodChangeEvent.methodName`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent.methodName`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "methodName"))]
    pub fn method_name(&self) -> String {
        match self.absent {}
    }

    /// `PaymentMethodChangeEvent.methodDetails`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent.methodDetails`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "methodDetails"))]
    pub fn method_details(&self) -> JsValue {
        match self.absent {}
    }
}

/// `PaymentRequestUpdateEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PaymentRequestUpdateEvent).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequestUpdateEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PaymentRequestUpdateEvent"))]
pub struct PaymentRequestUpdateEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for PaymentRequestUpdateEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for PaymentRequestUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PaymentRequestUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PaymentRequestUpdateEvent {}

impl Handle for PaymentRequestUpdateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PaymentRequestUpdateEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "PaymentRequestUpdateEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PaymentRequestUpdateEvent {
    /// `new PaymentRequestUpdateEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequestUpdateEvent.PaymentRequestUpdateEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PaymentRequestUpdateEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::PaymentRequestUpdateEvent,
        type_: &str,
    ) -> Result<PaymentRequestUpdateEvent, JsError> {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new PaymentRequestUpdateEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequestUpdateEvent.PaymentRequestUpdateEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PaymentRequestUpdateEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::web::sys::features::PaymentRequestUpdateEvent,
        type_: &str,
        event_init_dict: &PaymentRequestUpdateEventInit,
    ) -> Result<PaymentRequestUpdateEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }
}

/// The dictionary `PaymentMethodData`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PaymentMethodData {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "supportedMethods"))]
    pub supported_methods: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "data"))]
    pub data: Option<JsValue>,
}

/// The dictionary `PaymentDetailsInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PaymentDetailsInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displayItems"))]
    pub display_items: Option<Vec<PaymentItem>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "shippingOptions"))]
    pub shipping_options: Option<Vec<PaymentShippingOption>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifiers"))]
    pub modifiers: Option<Vec<PaymentDetailsModifier>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "id"))]
    pub id: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "total"))]
    pub total: PaymentItem,
}
