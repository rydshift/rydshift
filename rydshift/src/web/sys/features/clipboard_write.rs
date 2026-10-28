// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Clipboard.write`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.write`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardWrite {
    _detected: (),
}

impl ClipboardWrite {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Clipboard.write"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PressureObserver`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PressureObserver`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PressureObserver {
    _detected: (),
}

impl PressureObserver {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "PressureObserver"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PressureRecord`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PressureRecord`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PressureRecord {
    _detected: (),
}

impl PressureRecord {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "PressureRecord"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ContactAddress`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ContactAddress {
    _detected: (),
}

impl ContactAddress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "ContactAddress"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ContactsManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ContactsManager`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ContactsManager {
    _detected: (),
}

impl ContactsManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "ContactsManager"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ContentIndex`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ContentIndex`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ContentIndex {
    _detected: (),
}

impl ContentIndex {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "ContentIndex"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ContentIndexEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ContentIndexEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ContentIndexEvent {
    _detected: (),
}

impl ContentIndexEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "ContentIndexEvent"))]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CookieStore`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CookieStore {
    _detected: (),
}

impl CookieStore {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CookieStore"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CookieStoreManager`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CookieStoreManager`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CookieStoreManager {
    _detected: (),
}

impl CookieStoreManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CookieStoreManager"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CookieChangeEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CookieChangeEvent {
    _detected: (),
}

impl CookieChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CookieChangeEvent"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ExtendableCookieChangeEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ExtendableCookieChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExtendableCookieChangeEvent {
    _detected: (),
}

impl ExtendableCookieChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "ExtendableCookieChangeEvent")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CrashReportContext`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CrashReportContext`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CrashReportContext {
    _detected: (),
}

impl CrashReportContext {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CrashReportContext"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
