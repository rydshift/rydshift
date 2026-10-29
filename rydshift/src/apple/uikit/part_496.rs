// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
    /// `ObjectiveC.NSObject.shouldGroupAccessibilityChildren`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "shouldGroupAccessibilityChildren",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn should_group_accessibility_children(&self, main: MainThread) -> bool {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.shouldGroupAccessibilityChildren`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "shouldGroupAccessibilityChildren",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_should_group_accessibility_children(&self, main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityNavigationStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityNavigationStyle",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_navigation_style(
        &self,
        main: MainThread,
    ) -> UiAccessibilityNavigationStyle {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityNavigationStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityNavigationStyle",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_navigation_style(
        &self,
        main: MainThread,
        value: UiAccessibilityNavigationStyle,
    ) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityRespondsToUserInteraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityRespondsToUserInteraction",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_responds_to_user_interaction(&self, main: MainThread) -> bool {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityRespondsToUserInteraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityRespondsToUserInteraction",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_responds_to_user_interaction(&self, main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityUserInputLabels`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityUserInputLabels",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_user_input_labels(&self, main: MainThread) -> Option<Vec<String>> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityUserInputLabels`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityUserInputLabels",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_user_input_labels(&self, main: MainThread, value: Option<&[&str]>) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityAttributedUserInputLabels`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityAttributedUserInputLabels",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_attributed_user_input_labels(
        &self,
        main: MainThread,
    ) -> Option<Vec<NsAttributedString>> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityAttributedUserInputLabels`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityAttributedUserInputLabels",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_attributed_user_input_labels(
        &self,
        main: MainThread,
        value: Option<&[&NsAttributedString]>,
    ) {
        let _ = value;
        main.never()
    }
}
