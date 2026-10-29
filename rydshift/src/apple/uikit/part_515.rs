// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
    /// `ObjectiveC.NSObject.accessibilityIncrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityIncrement()", main_actor, module = "UIKit")
    )]
    pub fn accessibility_increment(&self, main: MainThread) {
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityDecrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDecrement()", main_actor, module = "UIKit")
    )]
    pub fn accessibility_decrement(&self, main: MainThread) {
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityZoomIn(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityZoomIn(at:)", main_actor, module = "UIKit")
    )]
    pub fn accessibility_zoom_in(&self, main: MainThread, point: CgPoint) -> bool {
        let _ = point;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityZoomOut(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityZoomOut(at:)", main_actor, module = "UIKit")
    )]
    pub fn accessibility_zoom_out(&self, main: MainThread, point: CgPoint) -> bool {
        let _ = point;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityScroll(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScroll(_:)", main_actor, module = "UIKit")
    )]
    pub fn accessibility_scroll(
        &self,
        main: MainThread,
        direction: UiAccessibilityScrollDirection,
    ) -> bool {
        let _ = direction;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityPerformEscape()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "accessibilityPerformEscape()",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_perform_escape(&self, main: MainThread) -> bool {
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityPerformMagicTap()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "accessibilityPerformMagicTap()",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_perform_magic_tap(&self, main: MainThread) -> bool {
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityCustomActions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityCustomActions",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_custom_actions(
        &self,
        main: MainThread,
    ) -> Option<Vec<UiAccessibilityCustomAction>> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityCustomActions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityCustomActions",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_custom_actions(
        &self,
        main: MainThread,
        value: Option<&[&UiAccessibilityCustomAction]>,
    ) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityDragSourceDescriptors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityDragSourceDescriptors",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_drag_source_descriptors(
        &self,
        main: MainThread,
    ) -> Option<Vec<UiAccessibilityLocationDescriptor>> {
        main.never()
    }
}
