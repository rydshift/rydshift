// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
    /// `ObjectiveC.NSObject.accessibilityPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityPath", main_actor, module = "UIKit")
    )]
    pub fn accessibility_path(&self, main: MainThread) -> Option<UiBezierPath> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityPath", set, main_actor, module = "UIKit")
    )]
    pub fn set_accessibility_path(&self, main: MainThread, value: Option<&UiBezierPath>) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityActivationPoint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityActivationPoint",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_activation_point(&self, main: MainThread) -> CgPoint {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityActivationPoint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityActivationPoint",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_activation_point(&self, main: MainThread, value: CgPoint) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityLanguage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityLanguage", main_actor, module = "UIKit")
    )]
    pub fn accessibility_language(&self, main: MainThread) -> Option<String> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityLanguage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityLanguage",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_language(&self, main: MainThread, value: Option<&str>) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityElementsHidden`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityElementsHidden",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_elements_hidden(&self, main: MainThread) -> bool {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityElementsHidden`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityElementsHidden",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_elements_hidden(&self, main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityViewIsModal`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityViewIsModal", main_actor, module = "UIKit")
    )]
    pub fn accessibility_view_is_modal(&self, main: MainThread) -> bool {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityViewIsModal`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityViewIsModal",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_view_is_modal(&self, main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }
}
