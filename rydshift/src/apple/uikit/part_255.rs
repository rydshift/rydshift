// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiNavigationController {
    /// Sets `UIKit.UINavigationController.viewControllers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewControllers", set))]
    pub fn set_view_controllers(&self, value: &[&UiViewController]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationController.setViewControllers(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setViewControllers(_:animated:)")
    )]
    pub fn set_view_controllers_animated(
        &self,
        view_controllers: &[&UiViewController],
        animated: bool,
    ) {
        let _ = (view_controllers, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationController.isNavigationBarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isNavigationBarHidden"))]
    pub fn is_navigation_bar_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationController.isNavigationBarHidden`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isNavigationBarHidden", set)
    )]
    pub fn set_is_navigation_bar_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationController.setNavigationBarHidden(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNavigationBarHidden(_:animated:)")
    )]
    pub fn set_navigation_bar_hidden(&self, hidden: bool, animated: bool) {
        let _ = (hidden, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationController.navigationBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "navigationBar"))]
    pub fn navigation_bar(&self) -> UiNavigationBar {
        match self.absent {}
    }

    /// `UIKit.UINavigationController.isToolbarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isToolbarHidden"))]
    pub fn is_toolbar_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationController.isToolbarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isToolbarHidden", set))]
    pub fn set_is_toolbar_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationController.setToolbarHidden(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setToolbarHidden(_:animated:)")
    )]
    pub fn set_toolbar_hidden(&self, hidden: bool, animated: bool) {
        let _ = (hidden, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationController.toolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolbar"))]
    pub fn toolbar(&self) -> Option<UiToolbar> {
        match self.absent {}
    }
}

impl UiNavigationController {
    /// `UIKit.UINavigationController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiNavigationControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiNavigationControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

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
}

impl UiNavigationController {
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
