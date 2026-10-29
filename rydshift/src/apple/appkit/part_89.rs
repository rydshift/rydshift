// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsButtonCell {
    /// `AppKit.NSButtonCell.imagePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePosition"))]
    pub fn image_position(&self) -> NsControlImagePosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.imagePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePosition", set))]
    pub fn set_image_position(&self, value: NsControlImagePosition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling"))]
    pub fn image_scaling(&self) -> NsImageScaling {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling", set))]
    pub fn set_image_scaling(&self, value: NsImageScaling) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.keyEquivalent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalent"))]
    pub fn key_equivalent(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.keyEquivalent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalent", set))]
    pub fn set_key_equivalent(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.keyEquivalentModifierMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalentModifierMask"))]
    pub fn key_equivalent_modifier_mask(&self) -> NsEventModifierFlags {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.keyEquivalentModifierMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "keyEquivalentModifierMask", set)
    )]
    pub fn set_key_equivalent_modifier_mask(&self, value: NsEventModifierFlags) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.isTransparent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTransparent"))]
    pub fn is_transparent(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.isTransparent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTransparent", set))]
    pub fn set_is_transparent(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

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
