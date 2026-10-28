// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyUiGestureRecognizerDelegate {
    /// An object that conforms to `UIKit.UIGestureRecognizerDelegate` by `value`'s impl of `UiGestureRecognizerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiGestureRecognizerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiGestureRecognizerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIGestureRecognizerDelegate`, which a type conforms to through an adapter: `AnyUiGestureRecognizerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIGestureRecognizerDelegate")
)]
pub trait UiGestureRecognizerDelegate: Sized + 'static {
    optional_requirement!("gestureRecognizer(_:shouldBeRequiredToFailBy:)" fn gesture_recognizer_should_be_required_to_fail_by(&self, main: MainThread, gesture_recognizer: UiGestureRecognizer, other_gesture_recognizer: UiGestureRecognizer) -> bool);
    optional_requirement!("gestureRecognizerShouldBegin(_:)" fn gesture_recognizer_should_begin(&self, main: MainThread, gesture_recognizer: UiGestureRecognizer) -> bool);
    optional_requirement!("gestureRecognizer(_:shouldReceive:)" fn gesture_recognizer_should_receive(&self, main: MainThread, gesture_recognizer: UiGestureRecognizer, touch: UiTouch) -> bool);
    optional_requirement!("gestureRecognizer(_:shouldRecognizeSimultaneouslyWith:)" fn gesture_recognizer_should_recognize_simultaneously_with(&self, main: MainThread, gesture_recognizer: UiGestureRecognizer, other_gesture_recognizer: UiGestureRecognizer) -> bool);
    optional_requirement!("gestureRecognizer(_:shouldRequireFailureOf:)" fn gesture_recognizer_should_require_failure_of(&self, main: MainThread, gesture_recognizer: UiGestureRecognizer, other_gesture_recognizer: UiGestureRecognizer) -> bool);
}

/// `UIKit.UIGestureRecognizer.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIGestureRecognizer.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiGestureRecognizerState(pub isize);

impl UiGestureRecognizerState {
    /// `UIKit.UIGestureRecognizer.State.possible`.
    pub const POSSIBLE: UiGestureRecognizerState = UiGestureRecognizerState(0);

    /// `UIKit.UIGestureRecognizer.State.began`.
    pub const BEGAN: UiGestureRecognizerState = UiGestureRecognizerState(1);

    /// `UIKit.UIGestureRecognizer.State.changed`.
    pub const CHANGED: UiGestureRecognizerState = UiGestureRecognizerState(2);

    /// `UIKit.UIGestureRecognizer.State.ended`.
    pub const ENDED: UiGestureRecognizerState = UiGestureRecognizerState(3);

    /// `UIKit.UIGestureRecognizer.State.cancelled`.
    pub const CANCELLED: UiGestureRecognizerState = UiGestureRecognizerState(4);

    /// `UIKit.UIGestureRecognizer.State.failed`.
    pub const FAILED: UiGestureRecognizerState = UiGestureRecognizerState(5);
}

/// `UIKit.UIGraphicsImageRenderer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGraphicsImageRenderer")
)]
pub struct UiGraphicsImageRenderer {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsImageRenderer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsImageRenderer {
    /// The value as a `UIKit.UIGraphicsRenderer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_graphics_renderer(&self) -> UiGraphicsRenderer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGraphicsImageRenderer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsImageRenderer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsImageRenderer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiGraphicsImageRenderer {
    /// `UIKit.UIGraphicsImageRenderer.init(size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(size:)"))]
    pub fn with_size(platform: Platform, size: CgSize) -> UiGraphicsImageRenderer {
        let _ = size;
        platform.never()
    }

    /// `UIKit.UIGraphicsImageRenderer.init(size:format:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(size:format:)"))]
    pub fn with_size_format(
        platform: Platform,
        size: CgSize,
        format: &UiGraphicsImageRendererFormat,
    ) -> UiGraphicsImageRenderer {
        let _ = (size, format);
        platform.never()
    }

    /// `UIKit.UIGraphicsImageRenderer.init(bounds:format:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bounds:format:)"))]
    pub fn with_bounds_format(
        platform: Platform,
        bounds: CgRect,
        format: &UiGraphicsImageRendererFormat,
    ) -> UiGraphicsImageRenderer {
        let _ = (bounds, format);
        platform.never()
    }

    /// `UIKit.UIGraphicsImageRenderer.image(actions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "image(actions:)", callback = "during")
    )]
    pub fn image(&self, actions: Box<dyn FnMut(UiGraphicsImageRendererContext)>) -> UiImage {
        let _ = actions;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRenderer.pngData(actions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "pngData(actions:)", callback = "during")
    )]
    pub fn png_data(&self, actions: Box<dyn FnMut(UiGraphicsImageRendererContext)>) -> Vec<u8> {
        let _ = actions;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRenderer.jpegData(withCompressionQuality:actions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "jpegData(withCompressionQuality:actions:)",
            callback = "during"
        )
    )]
    pub fn jpeg_data(
        &self,
        compression_quality: f64,
        actions: Box<dyn FnMut(UiGraphicsImageRendererContext)>,
    ) -> Vec<u8> {
        let _ = (compression_quality, actions);
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRenderer.init(bounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bounds:)"))]
    pub fn with_bounds(platform: Platform, bounds: CgRect) -> UiGraphicsImageRenderer {
        let _ = bounds;
        platform.never()
    }

    /// `UIKit.UIGraphicsImageRenderer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsImageRenderer {
        platform.never()
    }
}
