//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{DeviceOrientationEvent, Global, Window};

/// Proof that the scope has `GPURenderBundle`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundle`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuRenderBundle {
    _detected: (),
}

impl GpuRenderBundle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPURenderBundle"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPURenderBundleEncoder`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuRenderBundleEncoder {
    _detected: (),
}

impl GpuRenderBundleEncoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPURenderBundleEncoder"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPURenderBundleEncoder.setImmediates`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setImmediates`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuRenderBundleEncoderSetImmediates {
    _detected: (),
}

impl GpuRenderBundleEncoderSetImmediates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPURenderBundleEncoder.setImmediates")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUQueue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQueue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuQueue {
    _detected: (),
}

impl GpuQueue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUQueue"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUQuerySet`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQuerySet`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuQuerySet {
    _detected: (),
}

impl GpuQuerySet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUQuerySet"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUCanvasContext`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCanvasContext`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuCanvasContext {
    _detected: (),
}

impl GpuCanvasContext {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUCanvasContext"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUCanvasContext.getConfiguration`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCanvasContext.getConfiguration`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuCanvasContextGetConfiguration {
    _detected: (),
}

impl GpuCanvasContextGetConfiguration {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUCanvasContext.getConfiguration")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUDeviceLostInfo`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDeviceLostInfo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuDeviceLostInfo {
    _detected: (),
}

impl GpuDeviceLostInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUDeviceLostInfo"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUError`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUError`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuError {
    _detected: (),
}

impl GpuError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUError"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUValidationError`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUValidationError`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuValidationError {
    _detected: (),
}

impl GpuValidationError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUValidationError"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUOutOfMemoryError`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUOutOfMemoryError`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuOutOfMemoryError {
    _detected: (),
}

impl GpuOutOfMemoryError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUOutOfMemoryError"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUInternalError`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUInternalError`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuInternalError {
    _detected: (),
}

impl GpuInternalError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUInternalError"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUUncapturedErrorEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUUncapturedErrorEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuUncapturedErrorEvent {
    _detected: (),
}

impl GpuUncapturedErrorEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUUncapturedErrorEvent"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceOrientationEvent.absolute`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceOrientationEvent.absolute`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DeviceOrientationEventAbsolute {
    _detected: (),
}

impl DeviceOrientationEventAbsolute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "DeviceOrientationEvent.absolute")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceOrientationEvent.requestPermission`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DeviceOrientationEvent.requestPermission_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DeviceOrientationEventRequestPermission {
    _detected: (),
}

impl DeviceOrientationEventRequestPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "DeviceOrientationEvent.requestPermission")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceMotionEventAcceleration`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventAcceleration`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DeviceMotionEventAcceleration {
    _detected: (),
}

impl DeviceMotionEventAcceleration {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "DeviceMotionEventAcceleration")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceMotionEventRotationRate`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventRotationRate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DeviceMotionEventRotationRate {
    _detected: (),
}

impl DeviceMotionEventRotationRate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "DeviceMotionEventRotationRate")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
