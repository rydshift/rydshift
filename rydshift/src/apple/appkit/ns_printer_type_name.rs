// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSPrinter.TypeName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPrinter.TypeName")
)]
pub struct NsPrinterTypeName {
    pub(crate) absent: Absent,
}

impl Clone for NsPrinterTypeName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPrinterTypeName {
    /// `AppKit.NSPrinter.TypeName.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsPrinterTypeName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPrinter.TypeName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsPrinterTypeName {
        let _ = raw_value;
        platform.never()
    }
}

/// `AppKit.NSProgressIndicator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSProgressIndicator", main_actor)
)]
pub struct NsProgressIndicator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsProgressIndicator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsProgressIndicator {
    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSProgressIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsProgressIndicator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsProgressIndicator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsProgressIndicator {
    /// `AppKit.NSProgressIndicator.isIndeterminate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isIndeterminate"))]
    pub fn is_indeterminate(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSProgressIndicator.isIndeterminate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isIndeterminate", set))]
    pub fn set_is_indeterminate(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.doubleValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "doubleValue"))]
    pub fn double_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSProgressIndicator.doubleValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "doubleValue", set))]
    pub fn set_double_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.increment(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "increment(by:)"))]
    pub fn increment(&self, delta: f64) {
        let _ = delta;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue"))]
    pub fn min_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSProgressIndicator.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue", set))]
    pub fn set_min_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue"))]
    pub fn max_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSProgressIndicator.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue", set))]
    pub fn set_max_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.observedProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "observedProgress"))]
    pub fn observed_progress(&self) -> Option<Progress> {
        match self.absent {}
    }
}

impl NsProgressIndicator {
    /// Sets `AppKit.NSProgressIndicator.observedProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "observedProgress", set))]
    pub fn set_observed_progress(&self, value: Option<&Progress>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.usesThreadedAnimation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesThreadedAnimation"))]
    pub fn uses_threaded_animation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSProgressIndicator.usesThreadedAnimation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesThreadedAnimation", set)
    )]
    pub fn set_uses_threaded_animation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.startAnimation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startAnimation(_:)"))]
    pub fn start_animation(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.stopAnimation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopAnimation(_:)"))]
    pub fn stop_animation(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> NsProgressIndicatorStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSProgressIndicator.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&self, value: NsProgressIndicatorStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.sizeToFit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeToFit()"))]
    pub fn size_to_fit(&self) {
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.isDisplayedWhenStopped`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDisplayedWhenStopped"))]
    pub fn is_displayed_when_stopped(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSProgressIndicator.isDisplayedWhenStopped`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isDisplayedWhenStopped", set)
    )]
    pub fn set_is_displayed_when_stopped(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
