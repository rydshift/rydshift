// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsButtonCell {
    /// `AppKit.NSButtonCell.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque"))]
    pub fn is_opaque(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.imageDimsWhenDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageDimsWhenDisabled"))]
    pub fn image_dims_when_disabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.imageDimsWhenDisabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "imageDimsWhenDisabled", set)
    )]
    pub fn set_image_dims_when_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.showsBorderOnlyWhileMouseInside`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsBorderOnlyWhileMouseInside")
    )]
    pub fn shows_border_only_while_mouse_inside(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.showsBorderOnlyWhileMouseInside`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsBorderOnlyWhileMouseInside", set)
    )]
    pub fn set_shows_border_only_while_mouse_inside(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.sound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sound"))]
    pub fn sound(&self) -> Option<NsSound> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.sound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sound", set))]
    pub fn set_sound(&self, value: Option<&NsSound>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.setPeriodicDelay(_:interval:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setPeriodicDelay(_:interval:)")
    )]
    pub fn set_periodic_delay(&self, delay: f32, interval: f32) {
        let _ = (delay, interval);
        match self.absent {}
    }
}

impl NsButtonCell {
    /// `AppKit.NSButtonCell.performClick(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performClick(_:)"))]
    pub fn perform_click(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.mouseEntered(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseEntered(with:)"))]
    pub fn mouse_entered(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.mouseExited(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseExited(with:)"))]
    pub fn mouse_exited(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.drawBezel(withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawBezel(withFrame:in:)"))]
    pub fn draw_bezel(&self, frame: CgRect, control_view: &NsView) {
        let _ = (frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.drawImage(_:withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawImage(_:withFrame:in:)"))]
    pub fn draw_image(&self, image: &NsImage, frame: CgRect, control_view: &NsView) {
        let _ = (image, frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.drawTitle(_:withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawTitle(_:withFrame:in:)"))]
    pub fn draw_title(
        &self,
        title: &NsAttributedString,
        frame: CgRect,
        control_view: &NsView,
    ) -> CgRect {
        let _ = (title, frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsButtonCell {
        main.never()
    }
}

/// `AppKit.NSButtonTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSButtonTouchBarItem", main_actor)
)]
pub struct NsButtonTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsButtonTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsButtonTouchBarItem {
    /// The value as a `AppKit.NSTouchBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_touch_bar_item(&self) -> NsTouchBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSButtonTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsButtonTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsButtonTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
