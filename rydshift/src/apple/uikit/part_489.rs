// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
    /// `ObjectiveC.NSObject.accessibilityCustomRotors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityCustomRotors", main_actor, module = "UIKit")
    )]
    pub fn accessibility_custom_rotors(
        &self,
        main: MainThread,
    ) -> Option<Vec<UiAccessibilityCustomRotor>> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityCustomRotors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityCustomRotors",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_custom_rotors(
        &self,
        main: MainThread,
        value: Option<&[&UiAccessibilityCustomRotor]>,
    ) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.isAccessibilityElement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAccessibilityElement", main_actor, module = "UIKit")
    )]
    pub fn is_accessibility_element(&self, main: MainThread) -> bool {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.isAccessibilityElement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isAccessibilityElement",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_is_accessibility_element(&self, main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityLabel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityLabel", main_actor, module = "UIKit")
    )]
    pub fn accessibility_label(&self, main: MainThread) -> Option<String> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityLabel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityLabel", set, main_actor, module = "UIKit")
    )]
    pub fn set_accessibility_label(&self, main: MainThread, value: Option<&str>) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityAttributedLabel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityAttributedLabel",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_attributed_label(&self, main: MainThread) -> Option<NsAttributedString> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityAttributedLabel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityAttributedLabel",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_attributed_label(
        &self,
        main: MainThread,
        value: Option<&NsAttributedString>,
    ) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityHint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityHint", main_actor, module = "UIKit")
    )]
    pub fn accessibility_hint(&self, main: MainThread) -> Option<String> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityHint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityHint", set, main_actor, module = "UIKit")
    )]
    pub fn set_accessibility_hint(&self, main: MainThread, value: Option<&str>) {
        let _ = value;
        main.never()
    }
}
