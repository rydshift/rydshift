// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSharingServicePickerTouchBarItem {
    /// `AppKit.NSSharingServicePickerTouchBarItem.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsSharingServicePickerTouchBarItemDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingServicePickerTouchBarItem.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsSharingServicePickerTouchBarItemDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePickerTouchBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingServicePickerTouchBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePickerTouchBarItem.buttonTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonTitle"))]
    pub fn button_title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingServicePickerTouchBarItem.buttonTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonTitle", set))]
    pub fn set_button_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePickerTouchBarItem.buttonImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonImage"))]
    pub fn button_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingServicePickerTouchBarItem.buttonImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonImage", set))]
    pub fn set_button_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePickerTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsSharingServicePickerTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSSharingServicePickerTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<NsSharingServicePickerTouchBarItem> {
        let _ = coder;
        main.never()
    }
}

/// `any AppKit.NSSharingServicePickerTouchBarItemDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSSharingServicePickerTouchBarItemDelegate")
)]
pub struct AnyNsSharingServicePickerTouchBarItemDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSharingServicePickerTouchBarItemDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSharingServicePickerTouchBarItemDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSharingServicePickerTouchBarItemDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSSharingService.SharingContentScope`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSSharingService.SharingContentScope")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSharingServiceSharingContentScope(pub isize);

impl NsSharingServiceSharingContentScope {
    /// `AppKit.NSSharingService.SharingContentScope.item`.
    pub const ITEM: NsSharingServiceSharingContentScope = NsSharingServiceSharingContentScope(0);

    /// `AppKit.NSSharingService.SharingContentScope.partial`.
    pub const PARTIAL: NsSharingServiceSharingContentScope = NsSharingServiceSharingContentScope(1);

    /// `AppKit.NSSharingService.SharingContentScope.full`.
    pub const FULL: NsSharingServiceSharingContentScope = NsSharingServiceSharingContentScope(2);
}

/// `AppKit.NSSlider`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSSlider", main_actor))]
pub struct NsSlider {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSlider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSlider {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSSlider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSlider> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSlider) -> bool {
        let _ = other;
        match self.absent {}
    }
}
