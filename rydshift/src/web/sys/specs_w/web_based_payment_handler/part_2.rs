// What `web-based-payment-handler` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PaymentRequestEvent {
    /// `PaymentRequestEvent.openWindow`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.openWindow`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openWindow", throws, promise))]
    pub fn open_window(&self, url: &str) -> Promised<Result<Option<WindowClient>, JsError>> {
        let _ = url;
        match self.absent {}
    }

    /// `PaymentRequestEvent.changePaymentMethod`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changePaymentMethod`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "changePaymentMethod", throws, promise)
    )]
    pub fn change_payment_method(
        &self,
        feature: crate::web::sys::features::PaymentRequestEventChangePaymentMethod,
        method_name: &str,
    ) -> Promised<Result<Option<PaymentRequestDetailsUpdate>, JsError>> {
        let _ = (feature, method_name);
        match self.absent {}
    }

    /// `PaymentRequestEvent.changePaymentMethod`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changePaymentMethod`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "changePaymentMethod", throws, promise)
    )]
    pub fn change_payment_method_with_method_details(
        &self,
        feature: crate::web::sys::features::PaymentRequestEventChangePaymentMethod,
        method_name: &str,
        method_details: &JsValue,
    ) -> Promised<Result<Option<PaymentRequestDetailsUpdate>, JsError>> {
        let _ = (feature, method_name, method_details);
        match self.absent {}
    }

    /// `PaymentRequestEvent.changeShippingAddress`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changeShippingAddress`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "changeShippingAddress", throws, promise)
    )]
    pub fn change_shipping_address(
        &self,
        feature: crate::web::sys::features::PaymentRequestEventChangeShippingAddress,
    ) -> Promised<Result<Option<PaymentRequestDetailsUpdate>, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentRequestEvent.changeShippingAddress`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changeShippingAddress`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "changeShippingAddress", throws, promise)
    )]
    pub fn change_shipping_address_with_shipping_address(
        &self,
        feature: crate::web::sys::features::PaymentRequestEventChangeShippingAddress,
        shipping_address: &AddressInit,
    ) -> Promised<Result<Option<PaymentRequestDetailsUpdate>, JsError>> {
        let _ = (feature, shipping_address);
        match self.absent {}
    }

    /// `PaymentRequestEvent.changeShippingOption`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changeShippingOption`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "changeShippingOption", throws, promise)
    )]
    pub fn change_shipping_option(
        &self,
        feature: crate::web::sys::features::PaymentRequestEventChangeShippingOption,
        shipping_option: &str,
    ) -> Promised<Result<Option<PaymentRequestDetailsUpdate>, JsError>> {
        let _ = (feature, shipping_option);
        match self.absent {}
    }
}

/// The enumeration `PaymentDelegation`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PaymentDelegation {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "shippingAddress"))]
    ShippingAddress,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "payerName"))]
    PayerName,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "payerPhone"))]
    PayerPhone,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "payerEmail"))]
    PayerEmail,
}

/// The dictionary `PaymentRequestEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentRequestEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "topOrigin"))]
    pub top_origin: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "paymentRequestOrigin"))]
    pub payment_request_origin: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "paymentRequestId"))]
    pub payment_request_id: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "methodData"))]
    pub method_data: Option<Vec<PaymentMethodData>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "total"))]
    pub total: Option<PaymentCurrencyAmount>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifiers"))]
    pub modifiers: Option<Vec<PaymentDetailsModifier>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "paymentOptions"))]
    pub payment_options: Option<PaymentOptions>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "shippingOptions"))]
    pub shipping_options: Option<Vec<PaymentShippingOption>>,
}

/// The dictionary `PaymentRequestDetailsUpdate`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentRequestDetailsUpdate {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "error"))]
    pub error: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "total"))]
    pub total: Option<PaymentCurrencyAmount>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "modifiers"))]
    pub modifiers: Option<Vec<PaymentDetailsModifier>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "shippingOptions"))]
    pub shipping_options: Option<Vec<PaymentShippingOption>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "paymentMethodErrors"))]
    pub payment_method_errors: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "shippingAddressErrors"))]
    pub shipping_address_errors: Option<AddressErrors>,
}

/// The dictionary `AddressInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AddressInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "country"))]
    pub country: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "addressLine"))]
    pub address_line: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "region"))]
    pub region: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "city"))]
    pub city: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dependentLocality"))]
    pub dependent_locality: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "postalCode"))]
    pub postal_code: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sortingCode"))]
    pub sorting_code: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "organization"))]
    pub organization: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "recipient"))]
    pub recipient: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "phone"))]
    pub phone: Option<String>,
}
