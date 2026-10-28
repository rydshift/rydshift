// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSLevelIndicator.PlaceholderVisibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSLevelIndicator.PlaceholderVisibility")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLevelIndicatorPlaceholderVisibility(pub isize);

impl NsLevelIndicatorPlaceholderVisibility {
    /// `AppKit.NSLevelIndicator.PlaceholderVisibility.automatic`.
    pub const AUTOMATIC: NsLevelIndicatorPlaceholderVisibility =
        NsLevelIndicatorPlaceholderVisibility(0);

    /// `AppKit.NSLevelIndicator.PlaceholderVisibility.always`.
    pub const ALWAYS: NsLevelIndicatorPlaceholderVisibility =
        NsLevelIndicatorPlaceholderVisibility(1);

    /// `AppKit.NSLevelIndicator.PlaceholderVisibility.whileEditing`.
    pub const WHILE_EDITING: NsLevelIndicatorPlaceholderVisibility =
        NsLevelIndicatorPlaceholderVisibility(2);
}

/// `AppKit.NSLevelIndicator.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSLevelIndicator.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLevelIndicatorStyle(pub usize);

impl NsLevelIndicatorStyle {
    /// `AppKit.NSLevelIndicator.Style.relevancy`.
    pub const RELEVANCY: NsLevelIndicatorStyle = NsLevelIndicatorStyle(0);

    /// `AppKit.NSLevelIndicator.Style.continuousCapacity`.
    pub const CONTINUOUS_CAPACITY: NsLevelIndicatorStyle = NsLevelIndicatorStyle(1);

    /// `AppKit.NSLevelIndicator.Style.discreteCapacity`.
    pub const DISCRETE_CAPACITY: NsLevelIndicatorStyle = NsLevelIndicatorStyle(2);

    /// `AppKit.NSLevelIndicator.Style.rating`.
    pub const RATING: NsLevelIndicatorStyle = NsLevelIndicatorStyle(3);
}

/// `AppKit.NSLineBreakMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSLineBreakMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLineBreakMode(pub usize);

impl NsLineBreakMode {
    /// `AppKit.NSLineBreakMode.byWordWrapping`.
    pub const BY_WORD_WRAPPING: NsLineBreakMode = NsLineBreakMode(0);

    /// `AppKit.NSLineBreakMode.byCharWrapping`.
    pub const BY_CHAR_WRAPPING: NsLineBreakMode = NsLineBreakMode(1);

    /// `AppKit.NSLineBreakMode.byClipping`.
    pub const BY_CLIPPING: NsLineBreakMode = NsLineBreakMode(2);

    /// `AppKit.NSLineBreakMode.byTruncatingHead`.
    pub const BY_TRUNCATING_HEAD: NsLineBreakMode = NsLineBreakMode(3);

    /// `AppKit.NSLineBreakMode.byTruncatingTail`.
    pub const BY_TRUNCATING_TAIL: NsLineBreakMode = NsLineBreakMode(4);

    /// `AppKit.NSLineBreakMode.byTruncatingMiddle`.
    pub const BY_TRUNCATING_MIDDLE: NsLineBreakMode = NsLineBreakMode(5);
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
