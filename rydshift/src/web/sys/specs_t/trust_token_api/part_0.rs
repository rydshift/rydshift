// What `trust-token-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.hasPrivateToken`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasPrivateToken`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "hasPrivateToken", throws, promise)
    )]
    pub fn has_private_token(
        &self,
        feature: crate::web::sys::features::DocumentHasPrivateToken,
        issuer: &str,
    ) -> Promised<Result<bool, JsError>> {
        let _ = (feature, issuer);
        match self.absent {}
    }

    /// `Document.hasRedemptionRecord`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasRedemptionRecord`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "hasRedemptionRecord", throws, promise)
    )]
    pub fn has_redemption_record(
        &self,
        feature: crate::web::sys::features::DocumentHasRedemptionRecord,
        issuer: &str,
    ) -> Promised<Result<bool, JsError>> {
        let _ = (feature, issuer);
        match self.absent {}
    }
}

impl HtmliFrameElement {
    /// `HTMLIFrameElement.privateToken`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLIFrameElement.privateToken`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "privateToken"))]
    pub fn private_token(
        &self,
        feature: crate::web::sys::features::HtmliFrameElementPrivateToken,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLIFrameElement.privateToken`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLIFrameElement.privateToken`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "privateToken"))]
    pub fn set_private_token(
        &self,
        feature: crate::web::sys::features::HtmliFrameElementPrivateToken,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl XmlHttpRequest {
    /// `XMLHttpRequest.setPrivateToken`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XMLHttpRequest.setPrivateToken`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setPrivateToken", throws))]
    pub fn set_private_token(
        &self,
        feature: crate::web::sys::features::XmlHttpRequestSetPrivateToken,
        private_token: &PrivateToken,
    ) -> Result<(), InvalidStateError> {
        let _ = (feature, private_token);
        match self.absent {}
    }
}

/// The dictionary `PrivateToken`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PrivateToken {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "version"))]
    pub version: TokenVersion,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "operation"))]
    pub operation: OperationType,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "refreshPolicy"))]
    pub refresh_policy: Option<RefreshPolicy>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "issuers"))]
    pub issuers: Option<Vec<String>>,
}

/// The enumeration `TokenVersion`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TokenVersion {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "1"))]
    Value1,
}

/// The enumeration `OperationType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OperationType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "token-request"))]
    TokenRequest,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "send-redemption-record"))]
    SendRedemptionRecord,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "token-redemption"))]
    TokenRedemption,
}

/// The enumeration `RefreshPolicy`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RefreshPolicy {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "refresh"))]
    Refresh,
}
