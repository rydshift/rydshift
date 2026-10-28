// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsPopover {
    /// Sets `AppKit.NSPopover.contentViewController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentViewController", set)
    )]
    pub fn set_content_view_controller(&self, value: Option<&NsViewController>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopover.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize"))]
    pub fn content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopover.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize", set))]
    pub fn set_content_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopover.isShown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isShown"))]
    pub fn is_shown(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.isDetached`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDetached"))]
    pub fn is_detached(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.positioningRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "positioningRect"))]
    pub fn positioning_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopover.positioningRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "positioningRect", set))]
    pub fn set_positioning_rect(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopover.hasFullSizeContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasFullSizeContent"))]
    pub fn has_full_size_content(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopover.hasFullSizeContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasFullSizeContent", set))]
    pub fn set_has_full_size_content(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopover.show(relativeTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "show(relativeTo:)"))]
    pub fn show(&self, toolbar_item: &NsToolbarItem) {
        let _ = toolbar_item;
        match self.absent {}
    }
}
