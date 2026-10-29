// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
    /// `ObjectiveC.NSObject.accessibilityAttributedHint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityAttributedHint",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_attributed_hint(&self, main: MainThread) -> Option<NsAttributedString> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityAttributedHint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityAttributedHint",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_attributed_hint(
        &self,
        main: MainThread,
        value: Option<&NsAttributedString>,
    ) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityValue", main_actor, module = "UIKit")
    )]
    pub fn accessibility_value(&self, main: MainThread) -> Option<String> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityValue", set, main_actor, module = "UIKit")
    )]
    pub fn set_accessibility_value(&self, main: MainThread, value: Option<&str>) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityAttributedValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityAttributedValue",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_attributed_value(&self, main: MainThread) -> Option<NsAttributedString> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityAttributedValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityAttributedValue",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_attributed_value(
        &self,
        main: MainThread,
        value: Option<&NsAttributedString>,
    ) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityTraits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityTraits", main_actor, module = "UIKit")
    )]
    pub fn accessibility_traits(&self, main: MainThread) -> UiAccessibilityTraits {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityTraits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityTraits", set, main_actor, module = "UIKit")
    )]
    pub fn set_accessibility_traits(&self, main: MainThread, value: &UiAccessibilityTraits) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityFrame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityFrame", main_actor, module = "UIKit")
    )]
    pub fn accessibility_frame(&self, main: MainThread) -> CgRect {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityFrame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityFrame", set, main_actor, module = "UIKit")
    )]
    pub fn set_accessibility_frame(&self, main: MainThread, value: CgRect) {
        let _ = value;
        main.never()
    }
}
