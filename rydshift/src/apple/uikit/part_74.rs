// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAttachmentBehavior {
    /// `UIKit.UIAttachmentBehavior.init(item:attachedToAnchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(item:attachedToAnchor:)"))]
    pub fn with_item_attached_to_anchor(
        main: MainThread,
        item: &AnyUiDynamicItem,
        point: CgPoint,
    ) -> UiAttachmentBehavior {
        let _ = (item, point);
        main.never()
    }

    /// `UIKit.UIAttachmentBehavior.init(item:offsetFromCenter:attachedToAnchor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(item:offsetFromCenter:attachedToAnchor:)")
    )]
    pub fn with_item_offset_from_center_attached_to_anchor(
        main: MainThread,
        item: &AnyUiDynamicItem,
        offset: UiOffset,
        point: CgPoint,
    ) -> UiAttachmentBehavior {
        let _ = (item, offset, point);
        main.never()
    }

    /// `UIKit.UIAttachmentBehavior.init(item:attachedTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(item:attachedTo:)"))]
    pub fn with_item_attached_to(
        main: MainThread,
        item_1: &AnyUiDynamicItem,
        item_2: &AnyUiDynamicItem,
    ) -> UiAttachmentBehavior {
        let _ = (item_1, item_2);
        main.never()
    }

    /// `UIKit.UIAttachmentBehavior.init(item:offsetFromCenter:attachedTo:offsetFromCenter:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(item:offsetFromCenter:attachedTo:offsetFromCenter:)")
    )]
    pub fn with_item_offset_from_center_attached_to_offset_from_center(
        main: MainThread,
        item_1: &AnyUiDynamicItem,
        offset_1: UiOffset,
        item_2: &AnyUiDynamicItem,
        offset_2: UiOffset,
    ) -> UiAttachmentBehavior {
        let _ = (item_1, offset_1, item_2, offset_2);
        main.never()
    }

    /// `UIKit.UIAttachmentBehavior.slidingAttachment(with:attachedTo:attachmentAnchor:axisOfTranslation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "slidingAttachment(with:attachedTo:attachmentAnchor:axisOfTranslation:)"
        )
    )]
    pub fn sliding_attachment_with_attached_to_attachment_anchor_axis_of_translation(
        main: MainThread,
        item_1: &AnyUiDynamicItem,
        item_2: &AnyUiDynamicItem,
        point: CgPoint,
        axis: CgVector,
    ) -> UiAttachmentBehavior {
        let _ = (item_1, item_2, point, axis);
        main.never()
    }

    /// `UIKit.UIAttachmentBehavior.slidingAttachment(with:attachmentAnchor:axisOfTranslation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "slidingAttachment(with:attachmentAnchor:axisOfTranslation:)"
        )
    )]
    pub fn sliding_attachment_with_attachment_anchor_axis_of_translation(
        main: MainThread,
        item: &AnyUiDynamicItem,
        point: CgPoint,
        axis: CgVector,
    ) -> UiAttachmentBehavior {
        let _ = (item, point, axis);
        main.never()
    }

    /// `UIKit.UIAttachmentBehavior.limitAttachment(with:offsetFromCenter:attachedTo:offsetFromCenter:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "limitAttachment(with:offsetFromCenter:attachedTo:offsetFromCenter:)"
        )
    )]
    pub fn limit_attachment(
        main: MainThread,
        item_1: &AnyUiDynamicItem,
        offset_1: UiOffset,
        item_2: &AnyUiDynamicItem,
        offset_2: UiOffset,
    ) -> UiAttachmentBehavior {
        let _ = (item_1, offset_1, item_2, offset_2);
        main.never()
    }

    /// `UIKit.UIAttachmentBehavior.fixedAttachment(with:attachedTo:attachmentAnchor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "fixedAttachment(with:attachedTo:attachmentAnchor:)")
    )]
    pub fn fixed_attachment(
        main: MainThread,
        item_1: &AnyUiDynamicItem,
        item_2: &AnyUiDynamicItem,
        point: CgPoint,
    ) -> UiAttachmentBehavior {
        let _ = (item_1, item_2, point);
        main.never()
    }

    /// `UIKit.UIAttachmentBehavior.pinAttachment(with:attachedTo:attachmentAnchor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "pinAttachment(with:attachedTo:attachmentAnchor:)")
    )]
    pub fn pin_attachment(
        main: MainThread,
        item_1: &AnyUiDynamicItem,
        item_2: &AnyUiDynamicItem,
        point: CgPoint,
    ) -> UiAttachmentBehavior {
        let _ = (item_1, item_2, point);
        main.never()
    }

    /// `UIKit.UIAttachmentBehavior.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items"))]
    pub fn items(&self) -> Vec<AnyUiDynamicItem> {
        match self.absent {}
    }
}

impl UiAttachmentBehavior {
    /// `UIKit.UIAttachmentBehavior.attachedBehaviorType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachedBehaviorType"))]
    pub fn attached_behavior_type(&self) -> UiAttachmentBehaviorAttachmentType {
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.anchorPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchorPoint"))]
    pub fn anchor_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.anchorPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchorPoint", set))]
    pub fn set_anchor_point(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length", set))]
    pub fn set_length(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.damping`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "damping"))]
    pub fn damping(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.damping`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "damping", set))]
    pub fn set_damping(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.frequency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frequency"))]
    pub fn frequency(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.frequency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frequency", set))]
    pub fn set_frequency(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.frictionTorque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frictionTorque"))]
    pub fn friction_torque(&self) -> f64 {
        match self.absent {}
    }
}
