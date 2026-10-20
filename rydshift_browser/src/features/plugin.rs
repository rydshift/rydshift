//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, ImageData, Window, WorkerGlobalScope, WorkerNavigator};

/// Proof that the scope has `Plugin`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Plugin {
    _detected: (),
}

impl Plugin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Plugin"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Plugin.item`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin.item`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PluginItem {
    _detected: (),
}

impl PluginItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Plugin.item"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Plugin.namedItem`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin.namedItem`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PluginNamedItem {
    _detected: (),
}

impl PluginNamedItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Plugin.namedItem"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MimeType`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeType`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MimeType {
    _detected: (),
}

impl MimeType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MimeType"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageData.pixelFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ImageData.pixelFormat`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ImageDataPixelFormat {
    _detected: (),
}

impl ImageDataPixelFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ImageData.pixelFormat"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageData.colorSpace`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageData.colorSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ImageDataColorSpace {
    _detected: (),
}

impl ImageDataColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ImageData.colorSpace"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerGlobalScope.trustedTypes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.trustedTypes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WorkerGlobalScopeTrustedTypes {
    _detected: (),
}

impl WorkerGlobalScopeTrustedTypes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WorkerGlobalScope.trustedTypes")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerGlobalScope.scheduler`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WorkerGlobalScopeScheduler {
    _detected: (),
}

impl WorkerGlobalScopeScheduler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WorkerGlobalScope.scheduler")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SharedWorkerGlobalScope`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorkerGlobalScope`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SharedWorkerGlobalScope {
    _detected: (),
}

impl SharedWorkerGlobalScope {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SharedWorkerGlobalScope"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SharedWorker`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SharedWorker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SharedWorker {
    _detected: (),
}

impl SharedWorker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SharedWorker"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.serial`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WorkerNavigator.serial`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WorkerNavigatorSerial {
    _detected: (),
}

impl WorkerNavigatorSerial {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WorkerNavigator.serial"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.permissions`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerNavigator.permissions`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WorkerNavigatorPermissions {
    _detected: (),
}

impl WorkerNavigatorPermissions {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WorkerNavigator.permissions")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.serviceWorker`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerNavigator.serviceWorker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WorkerNavigatorServiceWorker {
    _detected: (),
}

impl WorkerNavigatorServiceWorker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WorkerNavigator.serviceWorker")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.hid`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.hid`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WorkerNavigatorHid {
    _detected: (),
}

impl WorkerNavigatorHid {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WorkerNavigator.hid"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.gpu`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WorkerNavigator.gpu`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WorkerNavigatorGpu {
    _detected: (),
}

impl WorkerNavigatorGpu {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WorkerNavigator.gpu"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.globalPrivacyControl`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.WorkerNavigator.globalPrivacyControl`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WorkerNavigatorGlobalPrivacyControl {
    _detected: (),
}

impl WorkerNavigatorGlobalPrivacyControl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WorkerNavigator.globalPrivacyControl")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WorkerNavigator.connection`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.connection`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WorkerNavigatorConnection {
    _detected: (),
}

impl WorkerNavigatorConnection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WorkerNavigator.connection"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}
