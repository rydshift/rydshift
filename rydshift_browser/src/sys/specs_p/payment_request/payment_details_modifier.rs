// What `payment-request` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `PaymentDetailsModifier`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PaymentDetailsModifier {
    #[cfg_attr(rydshift, rydshift::host(member = "supportedMethods"))]
    pub supported_methods: String,
    #[cfg_attr(rydshift, rydshift::host(member = "total"))]
    pub total: Option<PaymentItem>,
    #[cfg_attr(rydshift, rydshift::host(member = "additionalDisplayItems"))]
    pub additional_display_items: Option<Vec<PaymentItem>>,
    #[cfg_attr(rydshift, rydshift::host(member = "data"))]
    pub data: Option<JsValue>,
}

/// The dictionary `PaymentShippingOption`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PaymentShippingOption {
    #[cfg_attr(rydshift, rydshift::host(member = "id"))]
    pub id: String,
    #[cfg_attr(rydshift, rydshift::host(member = "label"))]
    pub label: String,
    #[cfg_attr(rydshift, rydshift::host(member = "amount"))]
    pub amount: PaymentCurrencyAmount,
    #[cfg_attr(rydshift, rydshift::host(member = "selected"))]
    pub selected: Option<bool>,
}

/// The dictionary `PaymentItem`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PaymentItem {
    #[cfg_attr(rydshift, rydshift::host(member = "label"))]
    pub label: String,
    #[cfg_attr(rydshift, rydshift::host(member = "amount"))]
    pub amount: PaymentCurrencyAmount,
    #[cfg_attr(rydshift, rydshift::host(member = "pending"))]
    pub pending: Option<bool>,
}

/// The dictionary `PaymentCurrencyAmount`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PaymentCurrencyAmount {
    #[cfg_attr(rydshift, rydshift::host(member = "currency"))]
    pub currency: String,
    #[cfg_attr(rydshift, rydshift::host(member = "value"))]
    pub value: String,
}

/// The dictionary `AddressErrors`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AddressErrors {
    #[cfg_attr(rydshift, rydshift::host(member = "addressLine"))]
    pub address_line: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "city"))]
    pub city: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "country"))]
    pub country: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "dependentLocality"))]
    pub dependent_locality: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "organization"))]
    pub organization: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "phone"))]
    pub phone: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "postalCode"))]
    pub postal_code: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "recipient"))]
    pub recipient: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "region"))]
    pub region: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "sortingCode"))]
    pub sorting_code: Option<String>,
}

/// The dictionary `PayerErrors`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PayerErrors {
    #[cfg_attr(rydshift, rydshift::host(member = "email"))]
    pub email: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "phone"))]
    pub phone: Option<String>,
}
