// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsComboButton {
    /// `AppKit.NSComboButton.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboButton.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboButton.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboButton.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboButton.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling"))]
    pub fn image_scaling(&self) -> NsImageScaling {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboButton.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling", set))]
    pub fn set_image_scaling(&self, value: NsImageScaling) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboButton.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> NsMenu {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboButton.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: &NsMenu) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboButton.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> NsComboButtonStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboButton.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&self, value: NsComboButtonStyle) {
        let _ = value;
        match self.absent {}
    }
}

impl NsComboButton {
    /// `AppKit.NSComboButton.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsComboButton {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSComboButton.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsComboButton> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSComboButton.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsComboButton {
        main.never()
    }
}

/// `AppKit.NSComboButton.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSComboButton.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsComboButtonStyle(pub isize);

impl NsComboButtonStyle {
    /// `AppKit.NSComboButton.Style.split`.
    pub const SPLIT: NsComboButtonStyle = NsComboButtonStyle(0);

    /// `AppKit.NSComboButton.Style.unified`.
    pub const UNIFIED: NsComboButtonStyle = NsComboButtonStyle(1);
}

/// `AppKit.NSCompositingOperation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSCompositingOperation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCompositingOperation(pub usize);

impl NsCompositingOperation {
    /// `AppKit.NSCompositingOperation.clear`.
    pub const CLEAR: NsCompositingOperation = NsCompositingOperation(0);

    /// `AppKit.NSCompositingOperation.copy`.
    pub const COPY: NsCompositingOperation = NsCompositingOperation(1);

    /// `AppKit.NSCompositingOperation.sourceOver`.
    pub const SOURCE_OVER: NsCompositingOperation = NsCompositingOperation(2);

    /// `AppKit.NSCompositingOperation.sourceIn`.
    pub const SOURCE_IN: NsCompositingOperation = NsCompositingOperation(3);

    /// `AppKit.NSCompositingOperation.sourceOut`.
    pub const SOURCE_OUT: NsCompositingOperation = NsCompositingOperation(4);

    /// `AppKit.NSCompositingOperation.sourceAtop`.
    pub const SOURCE_ATOP: NsCompositingOperation = NsCompositingOperation(5);

    /// `AppKit.NSCompositingOperation.destinationOver`.
    pub const DESTINATION_OVER: NsCompositingOperation = NsCompositingOperation(6);

    /// `AppKit.NSCompositingOperation.destinationIn`.
    pub const DESTINATION_IN: NsCompositingOperation = NsCompositingOperation(7);

    /// `AppKit.NSCompositingOperation.destinationOut`.
    pub const DESTINATION_OUT: NsCompositingOperation = NsCompositingOperation(8);

    /// `AppKit.NSCompositingOperation.destinationAtop`.
    pub const DESTINATION_ATOP: NsCompositingOperation = NsCompositingOperation(9);

    /// `AppKit.NSCompositingOperation.xor`.
    pub const XOR: NsCompositingOperation = NsCompositingOperation(10);

    /// `AppKit.NSCompositingOperation.plusDarker`.
    pub const PLUS_DARKER: NsCompositingOperation = NsCompositingOperation(11);

    /// `AppKit.NSCompositingOperation.plusLighter`.
    pub const PLUS_LIGHTER: NsCompositingOperation = NsCompositingOperation(13);

    /// `AppKit.NSCompositingOperation.multiply`.
    pub const MULTIPLY: NsCompositingOperation = NsCompositingOperation(14);

    /// `AppKit.NSCompositingOperation.screen`.
    pub const SCREEN: NsCompositingOperation = NsCompositingOperation(15);

    /// `AppKit.NSCompositingOperation.overlay`.
    pub const OVERLAY: NsCompositingOperation = NsCompositingOperation(16);

    /// `AppKit.NSCompositingOperation.darken`.
    pub const DARKEN: NsCompositingOperation = NsCompositingOperation(17);

    /// `AppKit.NSCompositingOperation.lighten`.
    pub const LIGHTEN: NsCompositingOperation = NsCompositingOperation(18);

    /// `AppKit.NSCompositingOperation.colorDodge`.
    pub const COLOR_DODGE: NsCompositingOperation = NsCompositingOperation(19);

    /// `AppKit.NSCompositingOperation.colorBurn`.
    pub const COLOR_BURN: NsCompositingOperation = NsCompositingOperation(20);

    /// `AppKit.NSCompositingOperation.softLight`.
    pub const SOFT_LIGHT: NsCompositingOperation = NsCompositingOperation(21);

    /// `AppKit.NSCompositingOperation.hardLight`.
    pub const HARD_LIGHT: NsCompositingOperation = NsCompositingOperation(22);

    /// `AppKit.NSCompositingOperation.difference`.
    pub const DIFFERENCE: NsCompositingOperation = NsCompositingOperation(23);

    /// `AppKit.NSCompositingOperation.exclusion`.
    pub const EXCLUSION: NsCompositingOperation = NsCompositingOperation(24);

    /// `AppKit.NSCompositingOperation.hue`.
    pub const HUE: NsCompositingOperation = NsCompositingOperation(25);

    /// `AppKit.NSCompositingOperation.saturation`.
    pub const SATURATION: NsCompositingOperation = NsCompositingOperation(26);

    /// `AppKit.NSCompositingOperation.color`.
    pub const COLOR: NsCompositingOperation = NsCompositingOperation(27);

    /// `AppKit.NSCompositingOperation.luminosity`.
    pub const LUMINOSITY: NsCompositingOperation = NsCompositingOperation(28);
}
