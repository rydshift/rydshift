// What `webrtc-identity` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcPeerConnection {
    /// `RTCPeerConnection.setIdentityProvider`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCPeerConnection.setIdentityProvider`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setIdentityProvider", throws))]
    pub fn set_identity_provider(
        &self,
        feature: crate::web::sys::features::RtcPeerConnectionSetIdentityProvider,
        provider: &str,
    ) -> Result<(), JsError> {
        let _ = (feature, provider);
        match self.absent {}
    }

    /// `RTCPeerConnection.setIdentityProvider`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCPeerConnection.setIdentityProvider`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setIdentityProvider", throws))]
    pub fn set_identity_provider_with_options(
        &self,
        feature: crate::web::sys::features::RtcPeerConnectionSetIdentityProvider,
        provider: &str,
        options: &RtcIdentityProviderOptions,
    ) -> Result<(), JsError> {
        let _ = (feature, provider, options);
        match self.absent {}
    }

    /// `RTCPeerConnection.getIdentityAssertion`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCPeerConnection.getIdentityAssertion`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getIdentityAssertion", throws, promise)
    )]
    pub fn get_identity_assertion(
        &self,
        feature: crate::web::sys::features::RtcPeerConnectionGetIdentityAssertion,
    ) -> Promised<Result<String, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCPeerConnection.peerIdentity`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCPeerConnection.peerIdentity`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "peerIdentity", throws, promise))]
    pub fn peer_identity(
        &self,
        feature: crate::web::sys::features::RtcPeerConnectionPeerIdentity,
    ) -> Promised<Result<JsValue, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCPeerConnection.idpLoginUrl`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCPeerConnection.idpLoginUrl`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "idpLoginUrl"))]
    pub fn idp_login_url(
        &self,
        feature: crate::web::sys::features::RtcPeerConnectionIdpLoginUrl,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }
}

impl RtcError {
    /// `RTCError.httpRequestStatusCode`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.RTCError.httpRequestStatusCode`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "httpRequestStatusCode"))]
    pub fn http_request_status_code(
        &self,
        feature: crate::web::sys::features::RtcErrorHttpRequestStatusCode,
    ) -> Option<i32> {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `RTCIdentityProviderOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct RtcIdentityProviderOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "protocol"))]
    pub protocol: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usernameHint"))]
    pub username_hint: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "peerIdentity"))]
    pub peer_identity: Option<String>,
}
