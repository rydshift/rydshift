// What `trust-token-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.hasPrivateToken`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasPrivateToken`).
    #[cfg_attr(rydshift, rydshift::host(method = "hasPrivateToken", throws, promise))]
    pub fn has_private_token(
        &self,
        feature: crate::features::DocumentHasPrivateToken,
        issuer: &str,
    ) -> Promised<Result<bool, JsError>> {
        let _ = (feature, issuer);
        match self.absent {}
    }

    /// `Document.hasRedemptionRecord`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasRedemptionRecord`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "hasRedemptionRecord", throws, promise)
    )]
    pub fn has_redemption_record(
        &self,
        feature: crate::features::DocumentHasRedemptionRecord,
        issuer: &str,
    ) -> Promised<Result<bool, JsError>> {
        let _ = (feature, issuer);
        match self.absent {}
    }
}

impl HtmliFrameElement {
    /// `HTMLIFrameElement.privateToken`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLIFrameElement.privateToken`).
    #[cfg_attr(rydshift, rydshift::host(getter = "privateToken"))]
    pub fn private_token(&self, feature: crate::features::HtmliFrameElementPrivateToken) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLIFrameElement.privateToken`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLIFrameElement.privateToken`).
    #[cfg_attr(rydshift, rydshift::host(setter = "privateToken"))]
    pub fn set_private_token(
        &self,
        feature: crate::features::HtmliFrameElementPrivateToken,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl XmlHttpRequest {
    /// `XMLHttpRequest.setPrivateToken`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XMLHttpRequest.setPrivateToken`).
    #[cfg_attr(rydshift, rydshift::host(method = "setPrivateToken", throws))]
    pub fn set_private_token(
        &self,
        feature: crate::features::XmlHttpRequestSetPrivateToken,
        private_token: &PrivateToken,
    ) -> Result<(), InvalidStateError> {
        let _ = (feature, private_token);
        match self.absent {}
    }
}

/// The dictionary `PrivateToken`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PrivateToken {
    #[cfg_attr(rydshift, rydshift::host(member = "version"))]
    pub version: TokenVersion,
    #[cfg_attr(rydshift, rydshift::host(member = "operation"))]
    pub operation: OperationType,
    #[cfg_attr(rydshift, rydshift::host(member = "refreshPolicy"))]
    pub refresh_policy: Option<RefreshPolicy>,
    #[cfg_attr(rydshift, rydshift::host(member = "issuers"))]
    pub issuers: Option<Vec<String>>,
}

/// The enumeration `TokenVersion`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TokenVersion {
    #[cfg_attr(rydshift, rydshift::host(value = "1"))]
    Value1,
}

/// The enumeration `OperationType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OperationType {
    #[cfg_attr(rydshift, rydshift::host(value = "token-request"))]
    TokenRequest,
    #[cfg_attr(rydshift, rydshift::host(value = "send-redemption-record"))]
    SendRedemptionRecord,
    #[cfg_attr(rydshift, rydshift::host(value = "token-redemption"))]
    TokenRedemption,
}

/// The enumeration `RefreshPolicy`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RefreshPolicy {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "refresh"))]
    Refresh,
}
