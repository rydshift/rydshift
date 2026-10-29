// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIAttachmentBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAttachmentBehavior", main_actor)
)]
pub struct UiAttachmentBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAttachmentBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAttachmentBehavior {
    /// The value as a `UIKit.UIDynamicBehavior`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_dynamic_behavior(&self) -> UiDynamicBehavior {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIAttachmentBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAttachmentBehavior> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAttachmentBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
