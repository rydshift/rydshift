// What `web-based-payment-handler` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PaymentRequestEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PaymentRequestEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PaymentRequestEvent"))]
pub struct PaymentRequestEvent {
    pub(in crate::web::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for PaymentRequestEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for PaymentRequestEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PaymentRequestEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PaymentRequestEvent {}

impl Handle for PaymentRequestEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PaymentRequestEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PaymentRequestEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PaymentRequestEvent {
    /// `new PaymentRequestEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.PaymentRequestEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PaymentRequestEvent"))]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::web::sys::features::PaymentRequestEvent,
        type_: &str,
    ) -> PaymentRequestEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new PaymentRequestEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.PaymentRequestEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PaymentRequestEvent"))]
    pub fn new_with_event_init_dict(
        scope: &WorkerGlobalScope,
        feature: crate::web::sys::features::PaymentRequestEvent,
        type_: &str,
        event_init_dict: &PaymentRequestEventInit,
    ) -> PaymentRequestEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `PaymentRequestEvent.topOrigin`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.topOrigin`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "topOrigin"))]
    pub fn top_origin(&self) -> String {
        match self.absent {}
    }

    /// `PaymentRequestEvent.paymentRequestOrigin`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.paymentRequestOrigin`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "paymentRequestOrigin"))]
    pub fn payment_request_origin(&self) -> String {
        match self.absent {}
    }

    /// `PaymentRequestEvent.paymentRequestId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.paymentRequestId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "paymentRequestId"))]
    pub fn payment_request_id(&self) -> String {
        match self.absent {}
    }

    /// `PaymentRequestEvent.methodData`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.methodData`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "methodData"))]
    pub fn method_data(&self) -> Vec<PaymentMethodData> {
        match self.absent {}
    }

    /// `PaymentRequestEvent.total`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.total`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "total"))]
    pub fn total(&self) -> JsValue {
        match self.absent {}
    }

    /// `PaymentRequestEvent.modifiers`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.modifiers`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "modifiers"))]
    pub fn modifiers(&self) -> Vec<PaymentDetailsModifier> {
        match self.absent {}
    }

    /// `PaymentRequestEvent.paymentOptions`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.paymentOptions`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "paymentOptions"))]
    pub fn payment_options(
        &self,
        feature: crate::web::sys::features::PaymentRequestEventPaymentOptions,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentRequestEvent.shippingOptions`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.shippingOptions`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shippingOptions"))]
    pub fn shipping_options(
        &self,
        feature: crate::web::sys::features::PaymentRequestEventShippingOptions,
    ) -> Option<Vec<PaymentShippingOption>> {
        let _ = feature;
        match self.absent {}
    }
}
