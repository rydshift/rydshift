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

impl NsObject {
    /// Sets `ObjectiveC.NSObject.accessibilityDragSourceDescriptors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityDragSourceDescriptors",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_drag_source_descriptors(
        &self,
        main: MainThread,
        value: Option<&[&UiAccessibilityLocationDescriptor]>,
    ) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityDropPointDescriptors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityDropPointDescriptors",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_drop_point_descriptors(
        &self,
        main: MainThread,
    ) -> Option<Vec<UiAccessibilityLocationDescriptor>> {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityDropPointDescriptors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityDropPointDescriptors",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_drop_point_descriptors(
        &self,
        main: MainThread,
        value: Option<&[&UiAccessibilityLocationDescriptor]>,
    ) {
        let _ = value;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityElementCount()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityElementCount()", main_actor, module = "UIKit")
    )]
    pub fn accessibility_element_count(&self, main: MainThread) -> isize {
        main.never()
    }

    /// `ObjectiveC.NSObject.index(ofAccessibilityElement:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "index(ofAccessibilityElement:)",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn index_(&self, main: MainThread, element: &NsObject) -> isize {
        let _ = element;
        main.never()
    }

    /// `ObjectiveC.NSObject.accessibilityContainerType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityContainerType",
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn accessibility_container_type(&self, main: MainThread) -> UiAccessibilityContainerType {
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityContainerType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityContainerType",
            set,
            main_actor,
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_container_type(
        &self,
        main: MainThread,
        value: UiAccessibilityContainerType,
    ) {
        let _ = value;
        main.never()
    }
}
