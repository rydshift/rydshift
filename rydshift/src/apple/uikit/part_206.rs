// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiNavigationController {
    /// `UIKit.UINavigationController.interactivePopGestureRecognizer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "interactivePopGestureRecognizer")
    )]
    pub fn interactive_pop_gesture_recognizer(&self) -> Option<UiGestureRecognizer> {
        match self.absent {}
    }

    /// `UIKit.UINavigationController.interactiveContentPopGestureRecognizer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "interactiveContentPopGestureRecognizer",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn interactive_content_pop_gesture_recognizer(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> Option<UiGestureRecognizer> {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UINavigationController.show(_:sender:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "show(_:sender:)"))]
    pub fn show(&self, vc: &UiViewController, sender: Option<&NsObject>) {
        let _ = (vc, sender);
        match self.absent {}
    }

    /// `UIKit.UINavigationController.hidesBarsWhenKeyboardAppears`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hidesBarsWhenKeyboardAppears")
    )]
    pub fn hides_bars_when_keyboard_appears(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationController.hidesBarsWhenKeyboardAppears`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hidesBarsWhenKeyboardAppears", set)
    )]
    pub fn set_hides_bars_when_keyboard_appears(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationController.hidesBarsOnSwipe`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesBarsOnSwipe"))]
    pub fn hides_bars_on_swipe(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationController.hidesBarsOnSwipe`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesBarsOnSwipe", set))]
    pub fn set_hides_bars_on_swipe(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationController.barHideOnSwipeGestureRecognizer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "barHideOnSwipeGestureRecognizer")
    )]
    pub fn bar_hide_on_swipe_gesture_recognizer(&self) -> UiPanGestureRecognizer {
        match self.absent {}
    }

    /// `UIKit.UINavigationController.hidesBarsWhenVerticallyCompact`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hidesBarsWhenVerticallyCompact")
    )]
    pub fn hides_bars_when_vertically_compact(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationController.hidesBarsWhenVerticallyCompact`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hidesBarsWhenVerticallyCompact", set)
    )]
    pub fn set_hides_bars_when_vertically_compact(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiNavigationController {
    /// `UIKit.UINavigationController.hidesBarsOnTap`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesBarsOnTap"))]
    pub fn hides_bars_on_tap(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationController.hidesBarsOnTap`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesBarsOnTap", set))]
    pub fn set_hides_bars_on_tap(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationController.barHideOnTapGestureRecognizer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "barHideOnTapGestureRecognizer")
    )]
    pub fn bar_hide_on_tap_gesture_recognizer(&self) -> UiTapGestureRecognizer {
        match self.absent {}
    }

    /// `UIKit.UINavigationController.hideShowBarDuration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hideShowBarDuration")
    )]
    pub fn hide_show_bar_duration(main: MainThread) -> f64 {
        main.never()
    }

    /// `UIKit.UINavigationController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiNavigationController {
        main.never()
    }
}

/// `UIKit.UINavigationController.Operation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UINavigationController.Operation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiNavigationControllerOperation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "push"))]
    Push,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pop"))]
    Pop,
}

/// `UIKit.UINavigationItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UINavigationItem", main_actor)
)]
pub struct UiNavigationItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiNavigationItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiNavigationItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UINavigationItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiNavigationItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiNavigationItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
