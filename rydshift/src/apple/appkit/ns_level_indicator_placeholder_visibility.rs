// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSLevelIndicator.PlaceholderVisibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSLevelIndicator.PlaceholderVisibility")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsLevelIndicatorPlaceholderVisibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "always"))]
    Always,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "whileEditing"))]
    WhileEditing,
}

/// `AppKit.NSLevelIndicator.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSLevelIndicator.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsLevelIndicatorStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "relevancy"))]
    Relevancy,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "continuousCapacity"))]
    ContinuousCapacity,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "discreteCapacity"))]
    DiscreteCapacity,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rating"))]
    Rating,
}

/// `AppKit.NSLineBreakMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSLineBreakMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsLineBreakMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byWordWrapping"))]
    ByWordWrapping,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byCharWrapping"))]
    ByCharWrapping,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byClipping"))]
    ByClipping,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byTruncatingHead"))]
    ByTruncatingHead,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byTruncatingTail"))]
    ByTruncatingTail,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "byTruncatingMiddle"))]
    ByTruncatingMiddle,
}

/// `AppKit.NSMagnificationGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSMagnificationGestureRecognizer", main_actor)
)]
pub struct NsMagnificationGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsMagnificationGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsMagnificationGestureRecognizer {
    /// The value as a `AppKit.NSGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_gesture_recognizer(&self) -> NsGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMagnificationGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMagnificationGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMagnificationGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMagnificationGestureRecognizer {
    /// `AppKit.NSMagnificationGestureRecognizer.magnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnification"))]
    pub fn magnification(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSMagnificationGestureRecognizer.magnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnification", set))]
    pub fn set_magnification(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMagnificationGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<NsMagnificationGestureRecognizer> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSMagnificationGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsMagnificationGestureRecognizer {
        main.never()
    }
}

/// `AppKit.NSMatrix`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSMatrix", main_actor))]
pub struct NsMatrix {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsMatrix {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsMatrix {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSMatrix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMatrix> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMatrix) -> bool {
        let _ = other;
        match self.absent {}
    }
}
