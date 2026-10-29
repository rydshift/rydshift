// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColorWell {
    /// `AppKit.NSColorWell.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorWell.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorWell.supportsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsAlpha"))]
    pub fn supports_alpha(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorWell.supportsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsAlpha", set))]
    pub fn set_supports_alpha(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorWell.maximumLinearExposure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumLinearExposure", available = "macOS 26.0")
    )]
    pub fn maximum_linear_exposure(&self, since: SinceMacos26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSColorWell.maximumLinearExposure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumLinearExposure", set, available = "macOS 26.0")
    )]
    pub fn set_maximum_linear_exposure(&self, since: SinceMacos26_0, value: f64) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSColorWell.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsColorWell {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSColorWell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsColorWell> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSColorWell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsColorWell {
        main.never()
    }
}

/// `AppKit.NSColorWell.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSColorWell.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsColorWellStyle(pub isize);

impl NsColorWellStyle {
    /// `AppKit.NSColorWell.Style.default`.
    pub const DEFAULT: NsColorWellStyle = NsColorWellStyle(0);

    /// `AppKit.NSColorWell.Style.minimal`.
    pub const MINIMAL: NsColorWellStyle = NsColorWellStyle(1);

    /// `AppKit.NSColorWell.Style.expanded`.
    pub const EXPANDED: NsColorWellStyle = NsColorWellStyle(2);
}

/// `AppKit.NSComboBox`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSComboBox", main_actor)
)]
pub struct NsComboBox {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsComboBox {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsComboBox {
    /// The value as a `AppKit.NSTextField`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_field(&self) -> NsTextField {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSComboBox`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsComboBox> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsComboBox) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsComboBox {
    /// `AppKit.NSComboBox.hasVerticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalScroller"))]
    pub fn has_vertical_scroller(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.hasVerticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalScroller", set))]
    pub fn set_has_vertical_scroller(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing"))]
    pub fn intercell_spacing(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing", set))]
    pub fn set_intercell_spacing(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.itemHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemHeight"))]
    pub fn item_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.itemHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemHeight", set))]
    pub fn set_item_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.numberOfVisibleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfVisibleItems"))]
    pub fn number_of_visible_items(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.numberOfVisibleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfVisibleItems", set))]
    pub fn set_number_of_visible_items(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.isButtonBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isButtonBordered"))]
    pub fn is_button_bordered(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.isButtonBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isButtonBordered", set))]
    pub fn set_is_button_bordered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
