// What `payment-request` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `PaymentOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requestPayerName"))]
    pub request_payer_name: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requestBillingAddress"))]
    pub request_billing_address: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requestPayerEmail"))]
    pub request_payer_email: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requestPayerPhone"))]
    pub request_payer_phone: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requestShipping"))]
    pub request_shipping: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "shippingType"))]
    pub shipping_type: Option<PaymentShippingType>,
}

/// The enumeration `PaymentShippingType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PaymentShippingType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "shipping"))]
    Shipping,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "delivery"))]
    Delivery,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "pickup"))]
    Pickup,
}

/// The enumeration `PaymentComplete`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PaymentComplete {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "fail"))]
    Fail,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "success"))]
    Success,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unknown"))]
    Unknown,
}

/// The dictionary `PaymentCompleteDetails`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentCompleteDetails {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "data"))]
    pub data: Option<JsValue>,
}

/// The dictionary `PaymentValidationErrors`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentValidationErrors {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "payer"))]
    pub payer: Option<PayerErrors>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "shippingAddress"))]
    pub shipping_address: Option<AddressErrors>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "error"))]
    pub error: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "paymentMethod"))]
    pub payment_method: Option<JsValue>,
}

/// The dictionary `PaymentMethodChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentMethodChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "methodName"))]
    pub method_name: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "methodDetails"))]
    pub method_details: Option<JsValue>,
}

/// The dictionary `PaymentRequestUpdateEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentRequestUpdateEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
}

/// The dictionary `PaymentDetailsModifier`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PaymentDetailsModifier {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "supportedMethods"))]
    pub supported_methods: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "total"))]
    pub total: Option<PaymentItem>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "additionalDisplayItems"))]
    pub additional_display_items: Option<Vec<PaymentItem>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "data"))]
    pub data: Option<JsValue>,
}

/// The dictionary `PaymentShippingOption`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PaymentShippingOption {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "id"))]
    pub id: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "amount"))]
    pub amount: PaymentCurrencyAmount,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "selected"))]
    pub selected: Option<bool>,
}

/// The dictionary `PaymentItem`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PaymentItem {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "amount"))]
    pub amount: PaymentCurrencyAmount,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pending"))]
    pub pending: Option<bool>,
}

/// The dictionary `PaymentCurrencyAmount`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PaymentCurrencyAmount {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "currency"))]
    pub currency: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "value"))]
    pub value: String,
}

/// The dictionary `AddressErrors`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AddressErrors {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "addressLine"))]
    pub address_line: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "city"))]
    pub city: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "country"))]
    pub country: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dependentLocality"))]
    pub dependent_locality: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "organization"))]
    pub organization: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "phone"))]
    pub phone: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "postalCode"))]
    pub postal_code: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "recipient"))]
    pub recipient: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "region"))]
    pub region: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sortingCode"))]
    pub sorting_code: Option<String>,
}

/// The dictionary `PayerErrors`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PayerErrors {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "email"))]
    pub email: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "phone"))]
    pub phone: Option<String>,
}
