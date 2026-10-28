// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
    /// `ObjectiveC.NSObject.accessibilityTextualContext`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityTextualContext",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_textual_context(
        &self,
        main: MainThread,
    ) -> Option<UiAccessibilityTextualContext> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityTextualContext`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityTextualContext",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_textual_context(
        &self,
        main: MainThread,
        value: Option<&UiAccessibilityTextualContext>,
    ) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityDirectTouchOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityDirectTouchOptions",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_direct_touch_options(
        &self,
        main: MainThread,
    ) -> UiAccessibilityDirectTouchOptions {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityDirectTouchOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityDirectTouchOptions",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_direct_touch_options(
        &self,
        main: MainThread,
        value: &UiAccessibilityDirectTouchOptions,
    ) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityExpandedStatus`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityExpandedStatus",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_expanded_status(&self, main: MainThread) -> UiAccessibilityExpandedStatus {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityExpandedStatus`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityExpandedStatus",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_expanded_status(
        &self,
        main: MainThread,
        value: UiAccessibilityExpandedStatus,
    ) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityElementDidBecomeFocused()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "accessibilityElementDidBecomeFocused()",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_element_did_become_focused(&self, main: MainThread) {
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityElementDidLoseFocus()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "accessibilityElementDidLoseFocus()",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_element_did_lose_focus(&self, main: MainThread) {
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityElementIsFocused()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "accessibilityElementIsFocused()",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_element_is_focused(&self, main: MainThread) -> bool {
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityActivate()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityActivate()", main_actor, module = "UIKit")
    )]
    pub fn accessibility_activate(&self, main: MainThread) -> bool {
        main.never()
    }
}
