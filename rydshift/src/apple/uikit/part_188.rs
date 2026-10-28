// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImageSymbolConfiguration {
    /// `UIKit.UIImage.SymbolConfiguration.init(locale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(locale:)"))]
    pub fn with_locale(platform: Platform, locale: Option<&Locale>) -> UiImageSymbolConfiguration {
        let _ = locale;
        platform.never()
    }

    /// `UIKit.UIImage.SymbolConfiguration.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UiImageSymbolConfiguration> {
        let _ = coder;
        platform.never()
    }
}

/// `UIKit.UIImage.SymbolScale`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIImage.SymbolScale"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImageSymbolScale {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
}

/// `UIKit.UIImage.SymbolWeight`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIImage.SymbolWeight"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiImageSymbolWeight {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ultraLight"))]
    UltraLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "thin"))]
    Thin,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "light"))]
    Light,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "semibold"))]
    Semibold,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bold"))]
    Bold,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "heavy"))]
    Heavy,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "black"))]
    Black,
}

/// `UIKit.UIImageView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIImageView", main_actor)
)]
pub struct UiImageView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiImageView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiImageView {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIImageView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiImageView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiImageView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiImageView {
    /// `UIKit.UIImageView.init(image:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(image:)"))]
    pub fn with_image(main: MainThread, image: Option<&UiImage>) -> UiImageView {
        let _ = image;
        main.never()
    }

    /// `UIKit.UIImageView.init(image:highlightedImage:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(image:highlightedImage:)"))]
    pub fn with_image_highlighted_image(
        main: MainThread,
        image: Option<&UiImage>,
        highlighted_image: Option<&UiImage>,
    ) -> UiImageView {
        let _ = (image, highlighted_image);
        main.never()
    }

    /// `UIKit.UIImageView.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.highlightedImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightedImage"))]
    pub fn highlighted_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.highlightedImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightedImage", set))]
    pub fn set_highlighted_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.preferredSymbolConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSymbolConfiguration")
    )]
    pub fn preferred_symbol_configuration(&self) -> Option<UiImageSymbolConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.preferredSymbolConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSymbolConfiguration", set)
    )]
    pub fn set_preferred_symbol_configuration(&self, value: Option<&UiImageSymbolConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.isUserInteractionEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUserInteractionEnabled"))]
    pub fn is_user_interaction_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.isUserInteractionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isUserInteractionEnabled", set)
    )]
    pub fn set_is_user_interaction_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
