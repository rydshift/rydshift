// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `ServiceWorkerGlobalScope.onbackgroundfetchclick`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchclick_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnbackgroundfetchclick {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnbackgroundfetchclick {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.onbackgroundfetchclick")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onsync`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.sync_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnsync {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnsync {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.onsync")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.oncontentdelete`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.contentdelete_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOncontentdelete {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOncontentdelete {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.oncontentdelete")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.cookieStore`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.cookieStore`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeCookieStore {
    _detected: (),
}

impl ServiceWorkerGlobalScopeCookieStore {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.cookieStore")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.oncookiechange`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.cookiechange_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOncookiechange {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOncookiechange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.oncookiechange")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onnotificationclick`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.notificationclick_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnnotificationclick {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnnotificationclick {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.onnotificationclick")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onnotificationclose`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.notificationclose_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnnotificationclose {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnnotificationclose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.onnotificationclose")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onperiodicsync`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.periodicsync_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnperiodicsync {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnperiodicsync {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.onperiodicsync")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onpushsubscriptionchange`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.pushsubscriptionchange_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnpushsubscriptionchange {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnpushsubscriptionchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.onpushsubscriptionchange")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.oncanmakepayment`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.canmakepayment_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOncanmakepayment {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOncanmakepayment {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.oncanmakepayment")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}
