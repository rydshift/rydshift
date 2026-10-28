// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIFocusUpdateContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFocusUpdateContext", main_actor)
)]
pub struct UiFocusUpdateContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFocusUpdateContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFocusUpdateContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusUpdateContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusUpdateContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusUpdateContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFocusUpdateContext {
    /// `UIKit.UIFocusUpdateContext.previouslyFocusedView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "previouslyFocusedView"))]
    pub fn previously_focused_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIFocusUpdateContext.nextFocusedView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextFocusedView"))]
    pub fn next_focused_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIFocusUpdateContext.previouslyFocusedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "previouslyFocusedItem"))]
    pub fn previously_focused_item(&self) -> Option<AnyUiFocusItem> {
        match self.absent {}
    }

    /// `UIKit.UIFocusUpdateContext.nextFocusedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextFocusedItem"))]
    pub fn next_focused_item(&self) -> Option<AnyUiFocusItem> {
        match self.absent {}
    }

    /// `UIKit.UIFocusUpdateContext.focusHeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusHeading"))]
    pub fn focus_heading(&self) -> UiFocusHeading {
        match self.absent {}
    }

    /// `UIKit.UIFocusUpdateContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFocusUpdateContext {
        main.never()
    }
}

/// `UIKit.UIFont`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIFont"))]
pub struct UiFont {
    pub(crate) absent: Absent,
}

impl Clone for UiFont {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFont {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFont`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFont> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFont) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFont {
    /// `UIKit.UIFont.preferredFont(forTextStyle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferredFont(forTextStyle:)")
    )]
    pub fn preferred_font_for_text_style(platform: Platform, style: &UiFontTextStyle) -> UiFont {
        let _ = style;
        platform.never()
    }

    /// `UIKit.UIFont.preferredFont(forTextStyle:compatibleWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferredFont(forTextStyle:compatibleWith:)")
    )]
    pub fn preferred_font_for_text_style_compatible_with(
        platform: Platform,
        style: &UiFontTextStyle,
        trait_collection: Option<&UiTraitCollection>,
    ) -> UiFont {
        let _ = (style, trait_collection);
        platform.never()
    }

    /// `UIKit.UIFont.init(name:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:size:)"))]
    pub fn with_name_size(platform: Platform, font_name: &str, font_size: f64) -> Option<UiFont> {
        let _ = (font_name, font_size);
        platform.never()
    }

    /// `UIKit.UIFont.familyNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "familyNames"))]
    pub fn family_names(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `UIKit.UIFont.fontNames(forFamilyName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "fontNames(forFamilyName:)")
    )]
    pub fn font_names(platform: Platform, family_name: &str) -> Vec<String> {
        let _ = family_name;
        platform.never()
    }

    /// `UIKit.UIFont.systemFont(ofSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "systemFont(ofSize:)"))]
    pub fn system_font_of_size(platform: Platform, font_size: f64) -> UiFont {
        let _ = font_size;
        platform.never()
    }

    /// `UIKit.UIFont.boldSystemFont(ofSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "boldSystemFont(ofSize:)")
    )]
    pub fn bold_system_font(platform: Platform, font_size: f64) -> UiFont {
        let _ = font_size;
        platform.never()
    }

    /// `UIKit.UIFont.italicSystemFont(ofSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "italicSystemFont(ofSize:)")
    )]
    pub fn italic_system_font(platform: Platform, font_size: f64) -> UiFont {
        let _ = font_size;
        platform.never()
    }

    /// `UIKit.UIFont.systemFont(ofSize:weight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "systemFont(ofSize:weight:)")
    )]
    pub fn system_font_of_size_weight(
        platform: Platform,
        font_size: f64,
        weight: &UiFontWeight,
    ) -> UiFont {
        let _ = (font_size, weight);
        platform.never()
    }

    /// `UIKit.UIFont.monospacedDigitSystemFont(ofSize:weight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "monospacedDigitSystemFont(ofSize:weight:)")
    )]
    pub fn monospaced_digit_system_font(
        platform: Platform,
        font_size: f64,
        weight: &UiFontWeight,
    ) -> UiFont {
        let _ = (font_size, weight);
        platform.never()
    }
}
