// What `payment-request` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PaymentRequestUpdateEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PaymentRequestUpdateEvent).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequestUpdateEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "PaymentRequestUpdateEvent"))]
pub struct PaymentRequestUpdateEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for PaymentRequestUpdateEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for PaymentRequestUpdateEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PaymentRequestUpdateEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PaymentRequestUpdateEvent {}

impl Handle for PaymentRequestUpdateEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PaymentRequestUpdateEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PaymentRequestUpdateEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PaymentRequestUpdateEvent {
    /// `new PaymentRequestUpdateEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequestUpdateEvent.PaymentRequestUpdateEvent`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "PaymentRequestUpdateEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::features::PaymentRequestUpdateEvent,
        type_: &str,
    ) -> Result<PaymentRequestUpdateEvent, JsError> {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new PaymentRequestUpdateEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequestUpdateEvent.PaymentRequestUpdateEvent`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "PaymentRequestUpdateEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::features::PaymentRequestUpdateEvent,
        type_: &str,
        event_init_dict: &PaymentRequestUpdateEventInit,
    ) -> Result<PaymentRequestUpdateEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }
}

/// The dictionary `PaymentMethodData`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PaymentMethodData {
    #[cfg_attr(rydshift, rydshift::host(member = "supportedMethods"))]
    pub supported_methods: String,
    #[cfg_attr(rydshift, rydshift::host(member = "data"))]
    pub data: Option<JsValue>,
}

/// The dictionary `PaymentDetailsInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PaymentDetailsInit {
    #[cfg_attr(rydshift, rydshift::host(member = "displayItems"))]
    pub display_items: Option<Vec<PaymentItem>>,
    #[cfg_attr(rydshift, rydshift::host(member = "shippingOptions"))]
    pub shipping_options: Option<Vec<PaymentShippingOption>>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifiers"))]
    pub modifiers: Option<Vec<PaymentDetailsModifier>>,
    #[cfg_attr(rydshift, rydshift::host(member = "id"))]
    pub id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "total"))]
    pub total: PaymentItem,
}

/// The dictionary `PaymentOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "requestPayerName"))]
    pub request_payer_name: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "requestBillingAddress"))]
    pub request_billing_address: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "requestPayerEmail"))]
    pub request_payer_email: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "requestPayerPhone"))]
    pub request_payer_phone: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "requestShipping"))]
    pub request_shipping: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "shippingType"))]
    pub shipping_type: Option<PaymentShippingType>,
}

/// The enumeration `PaymentShippingType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PaymentShippingType {
    #[cfg_attr(rydshift, rydshift::host(value = "shipping"))]
    Shipping,
    #[cfg_attr(rydshift, rydshift::host(value = "delivery"))]
    Delivery,
    #[cfg_attr(rydshift, rydshift::host(value = "pickup"))]
    Pickup,
}

/// The enumeration `PaymentComplete`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PaymentComplete {
    #[cfg_attr(rydshift, rydshift::host(value = "fail"))]
    Fail,
    #[cfg_attr(rydshift, rydshift::host(value = "success"))]
    Success,
    #[cfg_attr(rydshift, rydshift::host(value = "unknown"))]
    Unknown,
}

/// The dictionary `PaymentCompleteDetails`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentCompleteDetails {
    #[cfg_attr(rydshift, rydshift::host(member = "data"))]
    pub data: Option<JsValue>,
}

/// The dictionary `PaymentValidationErrors`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentValidationErrors {
    #[cfg_attr(rydshift, rydshift::host(member = "payer"))]
    pub payer: Option<PayerErrors>,
    #[cfg_attr(rydshift, rydshift::host(member = "shippingAddress"))]
    pub shipping_address: Option<AddressErrors>,
    #[cfg_attr(rydshift, rydshift::host(member = "error"))]
    pub error: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "paymentMethod"))]
    pub payment_method: Option<JsValue>,
}

/// The dictionary `PaymentMethodChangeEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentMethodChangeEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "methodName"))]
    pub method_name: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "methodDetails"))]
    pub method_details: Option<JsValue>,
}

/// The dictionary `PaymentRequestUpdateEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentRequestUpdateEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
}
