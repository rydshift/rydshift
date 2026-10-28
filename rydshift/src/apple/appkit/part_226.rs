// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPopUpButtonCell {
    /// `AppKit.NSPopUpButtonCell.performClick(withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performClick(withFrame:in:)"))]
    pub fn perform_click(&self, frame: CgRect, control_view: &NsView) {
        let _ = (frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.arrowPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrowPosition"))]
    pub fn arrow_position(&self) -> NsPopUpButtonArrowPosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopUpButtonCell.arrowPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrowPosition", set))]
    pub fn set_arrow_position(&self, value: NsPopUpButtonArrowPosition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.willPopUpNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willPopUpNotification")
    )]
    pub fn will_pop_up_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSPopUpButtonCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsPopUpButtonCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSPopUpButtonCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsPopUpButtonCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSPopUpButtonCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPopUpButtonCell {
        main.never()
    }
}

/// `AppKit.NSPopover`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSPopover", main_actor))]
pub struct NsPopover {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPopover {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPopover {
    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPopover`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPopover> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPopover) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPopover {
    /// `AppKit.NSPopover.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPopover {
        main.never()
    }

    /// `AppKit.NSPopover.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsPopover> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSPopover.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance"))]
    pub fn appearance(&self) -> Option<NsAppearance> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopover.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance", set))]
    pub fn set_appearance(&self, value: Option<&NsAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopover.effectiveAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "effectiveAppearance"))]
    pub fn effective_appearance(&self) -> NsAppearance {
        match self.absent {}
    }

    /// `AppKit.NSPopover.behavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behavior"))]
    pub fn behavior(&self) -> NsPopoverBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopover.behavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behavior", set))]
    pub fn set_behavior(&self, value: NsPopoverBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopover.animates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animates"))]
    pub fn animates(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopover.animates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animates", set))]
    pub fn set_animates(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopover.contentViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentViewController"))]
    pub fn content_view_controller(&self) -> Option<NsViewController> {
        match self.absent {}
    }
}
