// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `ObjectiveC.NSObject.accessibilityTextInputResponder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityTextInputResponder",
            main_actor,
            available = "iOS 18.1, macCatalyst 18.1",
            module = "UIKit"
        )
    )]
    pub fn accessibility_text_input_responder(
        &self,
        main: MainThread,
        since: SinceIos18_1Catalyst18_1,
    ) -> Option<AnyUiTextInput> {
        let _ = since;
        main.never()
    }

    /// Sets `ObjectiveC.NSObject.accessibilityTextInputResponder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "accessibilityTextInputResponder",
            set,
            main_actor,
            available = "iOS 18.1, macCatalyst 18.1",
            module = "UIKit"
        )
    )]
    pub fn set_accessibility_text_input_responder(
        &self,
        main: MainThread,
        since: SinceIos18_1Catalyst18_1,
        value: Option<&AnyUiTextInput>,
    ) {
        let _ = (since, value);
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

impl NsValue {
    /// `Foundation.NSValue.init(cgPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(cgPoint:)", module = "UIKit")
    )]
    pub fn with_cg_point(platform: Platform, point: CgPoint) -> NsValue {
        let _ = point;
        platform.never()
    }

    /// `Foundation.NSValue.init(cgVector:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(cgVector:)", module = "UIKit")
    )]
    pub fn with_cg_vector(platform: Platform, vector: CgVector) -> NsValue {
        let _ = vector;
        platform.never()
    }

    /// `Foundation.NSValue.init(cgSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(cgSize:)", module = "UIKit")
    )]
    pub fn with_cg_size(platform: Platform, size: CgSize) -> NsValue {
        let _ = size;
        platform.never()
    }

    /// `Foundation.NSValue.init(cgRect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(cgRect:)", module = "UIKit")
    )]
    pub fn with_cg_rect(platform: Platform, rect: CgRect) -> NsValue {
        let _ = rect;
        platform.never()
    }

    /// `Foundation.NSValue.init(cgAffineTransform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(cgAffineTransform:)", module = "UIKit")
    )]
    pub fn with_cg_affine_transform(platform: Platform, transform: CgAffineTransform) -> NsValue {
        let _ = transform;
        platform.never()
    }

    /// `Foundation.NSValue.init(uiEdgeInsets:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(uiEdgeInsets:)", module = "UIKit")
    )]
    pub fn with_ui_edge_insets(platform: Platform, insets: UiEdgeInsets) -> NsValue {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSValue.init(directionalEdgeInsets:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(directionalEdgeInsets:)", module = "UIKit")
    )]
    pub fn with_directional_edge_insets(
        platform: Platform,
        insets: NsDirectionalEdgeInsets,
    ) -> NsValue {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSValue.init(uiOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(uiOffset:)", module = "UIKit")
    )]
    pub fn with_ui_offset(platform: Platform, insets: UiOffset) -> NsValue {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSValue.cgPointValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "cgPointValue", module = "UIKit")
    )]
    pub fn cg_point_value(&self) -> CgPoint {
        match self.absent {}
    }

    /// `Foundation.NSValue.cgVectorValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "cgVectorValue", module = "UIKit")
    )]
    pub fn cg_vector_value(&self) -> CgVector {
        match self.absent {}
    }
}
