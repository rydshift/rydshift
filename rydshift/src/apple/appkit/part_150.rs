// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFontWidth {
    /// `AppKit.NSFont.Width.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: f64) -> NsFontWidth {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFont.Width.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: f64) -> NsFontWidth {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFont.Width.compressed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "compressed"))]
    pub fn compressed(platform: Platform) -> NsFontWidth {
        platform.never()
    }

    /// `AppKit.NSFont.Width.condensed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "condensed"))]
    pub fn condensed(platform: Platform) -> NsFontWidth {
        platform.never()
    }

    /// `AppKit.NSFont.Width.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> NsFontWidth {
        platform.never()
    }

    /// `AppKit.NSFont.Width.expanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "expanded"))]
    pub fn expanded(platform: Platform) -> NsFontWidth {
        platform.never()
    }
}

/// `AppKit.NSFormCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSFormCell", main_actor)
)]
pub struct NsFormCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsFormCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsFormCell {
    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSFormCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFormCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFormCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsFormCell {
    /// `AppKit.NSFormCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: Option<&str>) -> NsFormCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSFormCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsFormCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSFormCell.titleWidth(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "titleWidth(_:)"))]
    pub fn title_width_cg_size(&self, size: CgSize) -> f64 {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSFormCell.titleWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleWidth"))]
    pub fn title_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSFormCell.titleWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleWidth", set))]
    pub fn set_title_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFormCell.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSFormCell.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFormCell.titleFont`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleFont"))]
    pub fn title_font(&self) -> NsFont {
        match self.absent {}
    }

    /// Sets `AppKit.NSFormCell.titleFont`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleFont", set))]
    pub fn set_title_font(&self, value: &NsFont) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFormCell.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque"))]
    pub fn is_opaque(&self) -> bool {
        match self.absent {}
    }
}
