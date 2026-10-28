// What `payment-request` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `PaymentDetailsModifier`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct PaymentDetailsModifier {
    #[cfg_attr(rydshift, rydshift::web(member = "supportedMethods"))]
    pub supported_methods: String,
    #[cfg_attr(rydshift, rydshift::web(member = "total"))]
    pub total: Option<PaymentItem>,
    #[cfg_attr(rydshift, rydshift::web(member = "additionalDisplayItems"))]
    pub additional_display_items: Option<Vec<PaymentItem>>,
    #[cfg_attr(rydshift, rydshift::web(member = "data"))]
    pub data: Option<JsValue>,
}

/// The dictionary `PaymentShippingOption`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct PaymentShippingOption {
    #[cfg_attr(rydshift, rydshift::web(member = "id"))]
    pub id: String,
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: String,
    #[cfg_attr(rydshift, rydshift::web(member = "amount"))]
    pub amount: PaymentCurrencyAmount,
    #[cfg_attr(rydshift, rydshift::web(member = "selected"))]
    pub selected: Option<bool>,
}

/// The dictionary `PaymentItem`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct PaymentItem {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: String,
    #[cfg_attr(rydshift, rydshift::web(member = "amount"))]
    pub amount: PaymentCurrencyAmount,
    #[cfg_attr(rydshift, rydshift::web(member = "pending"))]
    pub pending: Option<bool>,
}

/// The dictionary `PaymentCurrencyAmount`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct PaymentCurrencyAmount {
    #[cfg_attr(rydshift, rydshift::web(member = "currency"))]
    pub currency: String,
    #[cfg_attr(rydshift, rydshift::web(member = "value"))]
    pub value: String,
}

/// The dictionary `AddressErrors`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct AddressErrors {
    #[cfg_attr(rydshift, rydshift::web(member = "addressLine"))]
    pub address_line: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "city"))]
    pub city: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "country"))]
    pub country: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "dependentLocality"))]
    pub dependent_locality: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "organization"))]
    pub organization: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "phone"))]
    pub phone: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "postalCode"))]
    pub postal_code: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "recipient"))]
    pub recipient: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "region"))]
    pub region: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "sortingCode"))]
    pub sorting_code: Option<String>,
}

/// The dictionary `PayerErrors`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct PayerErrors {
    #[cfg_attr(rydshift, rydshift::web(member = "email"))]
    pub email: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "phone"))]
    pub phone: Option<String>,
}
