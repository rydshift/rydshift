// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiColor {
    /// `UIKit.UIColor.lightGray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lightGray"))]
    pub fn light_gray(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.white`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "white"))]
    pub fn white(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.gray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gray"))]
    pub fn gray(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.red`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "red"))]
    pub fn red(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.green`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "green"))]
    pub fn green(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.blue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "blue"))]
    pub fn blue(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.cyan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cyan"))]
    pub fn cyan(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.yellow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "yellow"))]
    pub fn yellow(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.magenta`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "magenta"))]
    pub fn magenta(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.orange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "orange"))]
    pub fn orange(platform: Platform) -> UiColor {
        platform.never()
    }
}

impl UiColor {
    /// `UIKit.UIColor.purple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "purple"))]
    pub fn purple(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.brown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "brown"))]
    pub fn brown(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.clear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "clear"))]
    pub fn clear(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.set()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set()"))]
    pub fn set(&self) {
        match self.absent {}
    }

    /// `UIKit.UIColor.setFill()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFill()"))]
    pub fn set_fill(&self) {
        match self.absent {}
    }

    /// `UIKit.UIColor.setStroke()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setStroke()"))]
    pub fn set_stroke(&self) {
        match self.absent {}
    }

    /// `UIKit.UIColor.withAlphaComponent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withAlphaComponent(_:)"))]
    pub fn with_alpha_component(&self, alpha: f64) -> UiColor {
        let _ = alpha;
        match self.absent {}
    }

    /// `UIKit.UIColor.cgColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgColor"))]
    pub fn cg_color(&self) -> CgColor {
        match self.absent {}
    }

    /// `UIKit.UIColor.linearExposure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "linearExposure",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn linear_exposure(&self, since: SinceIos26_0Catalyst26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIColor.standardDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "standardDynamicRange",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn standard_dynamic_range(&self, since: SinceIos26_0Catalyst26_0) -> UiColor {
        let _ = since;
        match self.absent {}
    }
}

impl UiColor {
    /// `UIKit.UIColor.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UiColor> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.UIColor.init(named:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(named:)"))]
    pub fn with_named(platform: Platform, name: &str) -> Option<UiColor> {
        let _ = name;
        platform.never()
    }

    /// `UIKit.UIColor.init(named:in:compatibleWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(named:in:compatibleWith:)")
    )]
    pub fn with_named_in_compatible_with(
        platform: Platform,
        name: &str,
        bundle: Option<&Bundle>,
        trait_collection: Option<&UiTraitCollection>,
    ) -> Option<UiColor> {
        let _ = (name, bundle, trait_collection);
        platform.never()
    }

    /// `UIKit.UIColor.resolvedColor(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolvedColor(with:)"))]
    pub fn resolved_color(&self, trait_collection: &UiTraitCollection) -> UiColor {
        let _ = trait_collection;
        match self.absent {}
    }

    /// `UIKit.UIColor.withProminence(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withProminence(_:)"))]
    pub fn with_prominence(&self, prominence: UiColorProminence) -> UiColor {
        let _ = prominence;
        match self.absent {}
    }

    /// `UIKit.UIColor.prominence`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prominence"))]
    pub fn prominence(&self) -> UiColorProminence {
        match self.absent {}
    }

    /// `UIKit.UIColor.accessibilityName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityName"))]
    pub fn accessibility_name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIColor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIColor.readableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "readableTypeIdentifiersForItemProvider")
    )]
    pub fn readable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }
}
