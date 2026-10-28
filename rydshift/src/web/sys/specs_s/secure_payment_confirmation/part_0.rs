// What `secure-payment-confirmation` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PaymentRequest {
    /// `PaymentRequest.securePaymentConfirmationAvailability`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequest.securePaymentConfirmationAvailability_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "PaymentRequest.securePaymentConfirmationAvailability",
            throws,
            promise
        )
    )]
    pub fn secure_payment_confirmation_availability(
        scope: &Window,
        feature: crate::web::sys::features::PaymentRequestSecurePaymentConfirmationAvailability,
    ) -> Promised<Result<SecurePaymentConfirmationAvailability, JsError>> {
        let _ = feature;
        match scope.absent {}
    }

    /// `PaymentRequest.getSecurePaymentConfirmationCapabilities`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequest.getSecurePaymentConfirmationCapabilities_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "PaymentRequest.getSecurePaymentConfirmationCapabilities",
            throws,
            promise
        )
    )]
    pub fn get_secure_payment_confirmation_capabilities(
        scope: &Window,
        feature: crate::web::sys::features::PaymentRequestGetSecurePaymentConfirmationCapabilities,
    ) -> Promised<Result<Vec<(String, bool)>, JsError>> {
        let _ = feature;
        match scope.absent {}
    }
}

/// The enumeration `SecurePaymentConfirmationAvailability`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SecurePaymentConfirmationAvailability {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "available"))]
    Available,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unavailable-unknown-reason"))]
    UnavailableUnknownReason,
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(value = "unavailable-feature-not-enabled")
    )]
    UnavailableFeatureNotEnabled,
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(value = "unavailable-no-permission-policy")
    )]
    UnavailableNoPermissionPolicy,
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(value = "unavailable-no-user-verifying-platform-authenticator")
    )]
    UnavailableNoUserVerifyingPlatformAuthenticator,
}

/// The dictionary `AuthenticationExtensionsPaymentOutputs`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AuthenticationExtensionsPaymentOutputs {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "browserBoundSignature"))]
    pub browser_bound_signature: Option<BrowserBoundSignature>,
}

/// The dictionary `BrowserBoundSignature`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct BrowserBoundSignature {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signature"))]
    pub signature: Vec<u8>,
}

/// The dictionary `AuthenticationExtensionsPaymentInputs`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AuthenticationExtensionsPaymentInputs {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "isPayment"))]
    pub is_payment: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "browserBoundPubKeyCredParams"))]
    pub browser_bound_pub_key_cred_params: Option<Vec<PublicKeyCredentialParameters>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rpId"))]
    pub rp_id: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "topOrigin"))]
    pub top_origin: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "payeeName"))]
    pub payee_name: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "payeeOrigin"))]
    pub payee_origin: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "paymentEntitiesLogos"))]
    pub payment_entities_logos: Option<Vec<PaymentEntityLogo>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "total"))]
    pub total: Option<PaymentCurrencyAmount>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "instrument"))]
    pub instrument: Option<PaymentCredentialInstrument>,
}

/// The dictionary `PaymentEntityLogo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PaymentEntityLogo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "url"))]
    pub url: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: String,
}

/// The dictionary `PaymentCredentialInstrument`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PaymentCredentialInstrument {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displayName"))]
    pub display_name: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "icon"))]
    pub icon: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iconMustBeShown"))]
    pub icon_must_be_shown: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "details"))]
    pub details: Option<String>,
}
