// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImageSymbolConfiguration {
    /// `AppKit.NSImage.SymbolConfiguration.init(pointSize:weight:scale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pointSize:weight:scale:)"))]
    pub fn with_point_size_weight_scale(
        platform: Platform,
        point_size: f64,
        weight: &NsFontWeight,
        scale: NsImageSymbolScale,
    ) -> NsImageSymbolConfiguration {
        let _ = (point_size, weight, scale);
        platform.never()
    }

    /// `AppKit.NSImage.SymbolConfiguration.init(pointSize:weight:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pointSize:weight:)"))]
    pub fn with_point_size_weight(
        platform: Platform,
        point_size: f64,
        weight: &NsFontWeight,
    ) -> NsImageSymbolConfiguration {
        let _ = (point_size, weight);
        platform.never()
    }

    /// `AppKit.NSImage.SymbolConfiguration.init(textStyle:scale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textStyle:scale:)"))]
    pub fn with_text_style_scale(
        platform: Platform,
        style: &NsFontTextStyle,
        scale: NsImageSymbolScale,
    ) -> NsImageSymbolConfiguration {
        let _ = (style, scale);
        platform.never()
    }

    /// `AppKit.NSImage.SymbolConfiguration.init(textStyle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textStyle:)"))]
    pub fn with_text_style(
        platform: Platform,
        style: &NsFontTextStyle,
    ) -> NsImageSymbolConfiguration {
        let _ = style;
        platform.never()
    }

    /// `AppKit.NSImage.SymbolConfiguration.init(scale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(scale:)"))]
    pub fn with_scale(platform: Platform, scale: NsImageSymbolScale) -> NsImageSymbolConfiguration {
        let _ = scale;
        platform.never()
    }

    /// `AppKit.NSImage.SymbolConfiguration.preferringMonochrome()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferringMonochrome()")
    )]
    pub fn preferring_monochrome(platform: Platform) -> NsImageSymbolConfiguration {
        platform.never()
    }

    /// `AppKit.NSImage.SymbolConfiguration.preferringHierarchical()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferringHierarchical()")
    )]
    pub fn preferring_hierarchical(platform: Platform) -> NsImageSymbolConfiguration {
        platform.never()
    }

    /// `AppKit.NSImage.SymbolConfiguration.init(hierarchicalColor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(hierarchicalColor:)"))]
    pub fn with_hierarchical_color(
        platform: Platform,
        hierarchical_color: &NsColor,
    ) -> NsImageSymbolConfiguration {
        let _ = hierarchical_color;
        platform.never()
    }

    /// `AppKit.NSImage.SymbolConfiguration.init(paletteColors:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(paletteColors:)"))]
    pub fn with_palette_colors(
        platform: Platform,
        palette_colors: &[&NsColor],
    ) -> NsImageSymbolConfiguration {
        let _ = palette_colors;
        platform.never()
    }

    /// `AppKit.NSImage.SymbolConfiguration.preferringMulticolor()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferringMulticolor()")
    )]
    pub fn preferring_multicolor(platform: Platform) -> NsImageSymbolConfiguration {
        platform.never()
    }
}

impl NsImageSymbolConfiguration {
    /// `AppKit.NSImage.SymbolConfiguration.applying(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "applying(_:)"))]
    pub fn applying(
        &self,
        configuration: &NsImageSymbolConfiguration,
    ) -> NsImageSymbolConfiguration {
        let _ = configuration;
        match self.absent {}
    }

    /// `AppKit.NSImage.SymbolConfiguration.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsImageSymbolConfiguration> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSImage.SymbolConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsImageSymbolConfiguration {
        platform.never()
    }

    /// `AppKit.NSImage.SymbolConfiguration.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSImage.SymbolConfiguration.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSImage.SymbolScale`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSImage.SymbolScale"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageSymbolScale {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
}

/// `AppKit.NSImageView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSImageView", main_actor)
)]
pub struct NsImageView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsImageView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsImageView {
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

    /// The value, where `object` is a `AppKit.NSImageView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsImageView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsImageView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
