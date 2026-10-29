// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIControl`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIControl", main_actor))]
pub struct UiControl {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiControl {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiControl {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiControl> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiControl) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiControl {
    /// `UIKit.UIControl.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiControl {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIControl.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiControl> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIControl.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiControl {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UIControl.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIControl.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIControl.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected"))]
    pub fn is_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIControl.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected", set))]
    pub fn set_is_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIControl.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIControl.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIControl.contentVerticalAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentVerticalAlignment"))]
    pub fn content_vertical_alignment(&self) -> UiControlContentVerticalAlignment {
        match self.absent {}
    }
}

impl UiControl {
    /// Sets `UIKit.UIControl.contentVerticalAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentVerticalAlignment", set)
    )]
    pub fn set_content_vertical_alignment(&self, value: UiControlContentVerticalAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIControl.contentHorizontalAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentHorizontalAlignment")
    )]
    pub fn content_horizontal_alignment(&self) -> UiControlContentHorizontalAlignment {
        match self.absent {}
    }

    /// Sets `UIKit.UIControl.contentHorizontalAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentHorizontalAlignment", set)
    )]
    pub fn set_content_horizontal_alignment(&self, value: UiControlContentHorizontalAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIControl.effectiveContentHorizontalAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "effectiveContentHorizontalAlignment")
    )]
    pub fn effective_content_horizontal_alignment(&self) -> UiControlContentHorizontalAlignment {
        match self.absent {}
    }

    /// `UIKit.UIControl.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> UiControlState {
        match self.absent {}
    }

    /// `UIKit.UIControl.isTracking`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTracking"))]
    pub fn is_tracking(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIControl.isTouchInside`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTouchInside"))]
    pub fn is_touch_inside(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIControl.beginTracking(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginTracking(_:with:)"))]
    pub fn begin_tracking(&self, touch: &UiTouch, event: Option<&UiEvent>) -> bool {
        let _ = (touch, event);
        match self.absent {}
    }

    /// `UIKit.UIControl.continueTracking(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "continueTracking(_:with:)"))]
    pub fn continue_tracking(&self, touch: &UiTouch, event: Option<&UiEvent>) -> bool {
        let _ = (touch, event);
        match self.absent {}
    }

    /// `UIKit.UIControl.endTracking(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endTracking(_:with:)"))]
    pub fn end_tracking(&self, touch: Option<&UiTouch>, event: Option<&UiEvent>) {
        let _ = (touch, event);
        match self.absent {}
    }
}
