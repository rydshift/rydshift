// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITraitCollection`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITraitCollection"))]
pub struct UiTraitCollection {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitCollection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTraitCollection {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITraitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTraitCollection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTraitCollection) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTraitCollection {
    /// `UIKit.UITraitCollection.typesettingLanguage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typesettingLanguage"))]
    pub fn typesetting_language(&self) -> Option<LocaleLanguage> {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(typesettingLanguage:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(typesettingLanguage:)"))]
    pub fn with_typesetting_language(
        platform: Platform,
        typesetting_language: Option<&LocaleLanguage>,
    ) -> UiTraitCollection {
        let _ = typesetting_language;
        platform.never()
    }

    /// `UIKit.UITraitCollection.resolvesNaturalAlignmentWithBaseWritingDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "resolvesNaturalAlignmentWithBaseWritingDirection",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn resolves_natural_alignment_with_base_writing_direction(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(resolvesNaturalAlignmentWithBaseWritingDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(resolvesNaturalAlignmentWithBaseWritingDirection:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn with_resolves_natural_alignment_with_base_writing_direction(
        platform: Platform,
        since: SinceIos26_0Catalyst26_0,
        resolves_natural_alignment_with_base_writing_direction: bool,
    ) -> UiTraitCollection {
        let _ = (
            since,
            resolves_natural_alignment_with_base_writing_direction,
        );
        platform.never()
    }

    /// `UIKit.UITraitCollection.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiTraitCollection {
        platform.never()
    }

    /// `UIKit.UITraitCollection.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UiTraitCollection> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.UITraitCollection.init(userInterfaceIdiom:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(userInterfaceIdiom:)"))]
    pub fn with_user_interface_idiom(
        platform: Platform,
        idiom: UiUserInterfaceIdiom,
    ) -> UiTraitCollection {
        let _ = idiom;
        platform.never()
    }

    /// `UIKit.UITraitCollection.userInterfaceIdiom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userInterfaceIdiom"))]
    pub fn user_interface_idiom(&self) -> UiUserInterfaceIdiom {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(userInterfaceStyle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(userInterfaceStyle:)"))]
    pub fn with_user_interface_style(
        platform: Platform,
        user_interface_style: UiUserInterfaceStyle,
    ) -> UiTraitCollection {
        let _ = user_interface_style;
        platform.never()
    }

    /// `UIKit.UITraitCollection.userInterfaceStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userInterfaceStyle"))]
    pub fn user_interface_style(&self) -> UiUserInterfaceStyle {
        match self.absent {}
    }
}

impl UiTraitCollection {
    /// `UIKit.UITraitCollection.init(layoutDirection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(layoutDirection:)"))]
    pub fn with_layout_direction(
        platform: Platform,
        layout_direction: UiTraitEnvironmentLayoutDirection,
    ) -> UiTraitCollection {
        let _ = layout_direction;
        platform.never()
    }

    /// `UIKit.UITraitCollection.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection"))]
    pub fn layout_direction(&self) -> UiTraitEnvironmentLayoutDirection {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(displayScale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(displayScale:)"))]
    pub fn with_display_scale(platform: Platform, scale: f64) -> UiTraitCollection {
        let _ = scale;
        platform.never()
    }

    /// `UIKit.UITraitCollection.displayScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayScale"))]
    pub fn display_scale(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(horizontalSizeClass:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(horizontalSizeClass:)"))]
    pub fn with_horizontal_size_class(
        platform: Platform,
        horizontal_size_class: UiUserInterfaceSizeClass,
    ) -> UiTraitCollection {
        let _ = horizontal_size_class;
        platform.never()
    }

    /// `UIKit.UITraitCollection.horizontalSizeClass`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalSizeClass"))]
    pub fn horizontal_size_class(&self) -> UiUserInterfaceSizeClass {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(verticalSizeClass:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(verticalSizeClass:)"))]
    pub fn with_vertical_size_class(
        platform: Platform,
        vertical_size_class: UiUserInterfaceSizeClass,
    ) -> UiTraitCollection {
        let _ = vertical_size_class;
        platform.never()
    }

    /// `UIKit.UITraitCollection.verticalSizeClass`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalSizeClass"))]
    pub fn vertical_size_class(&self) -> UiUserInterfaceSizeClass {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(forceTouchCapability:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forceTouchCapability:)"))]
    pub fn with_force_touch_capability(
        platform: Platform,
        capability: UiForceTouchCapability,
    ) -> UiTraitCollection {
        let _ = capability;
        platform.never()
    }

    /// `UIKit.UITraitCollection.forceTouchCapability`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "forceTouchCapability"))]
    pub fn force_touch_capability(&self) -> UiForceTouchCapability {
        match self.absent {}
    }
}
