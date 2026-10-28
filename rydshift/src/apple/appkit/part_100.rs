// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColorWell {
    /// `AppKit.NSColorWell.init(style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:)"))]
    pub fn with_style(main: MainThread, style: NsColorWellStyle) -> NsColorWell {
        let _ = style;
        main.never()
    }

    /// `AppKit.NSColorWell.deactivate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deactivate()"))]
    pub fn deactivate(&self) {
        match self.absent {}
    }

    /// `AppKit.NSColorWell.activate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activate(_:)"))]
    pub fn activate(&self, exclusive: bool) {
        let _ = exclusive;
        match self.absent {}
    }

    /// `AppKit.NSColorWell.isActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActive"))]
    pub fn is_active(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSColorWell.drawWell(inside:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawWell(inside:)"))]
    pub fn draw_well(&self, inside_rect: CgRect) {
        let _ = inside_rect;
        match self.absent {}
    }

    /// `AppKit.NSColorWell.takeColorFrom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "takeColorFrom(_:)"))]
    pub fn take_color_from(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSColorWell.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorWell.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorWell.colorWellStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorWellStyle"))]
    pub fn color_well_style(&self) -> NsColorWellStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorWell.colorWellStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorWellStyle", set))]
    pub fn set_color_well_style(&self, value: NsColorWellStyle) {
        let _ = value;
        match self.absent {}
    }
}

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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSColorWell.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsColorWellStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "minimal"))]
    Minimal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "expanded"))]
    Expanded,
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
