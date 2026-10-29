// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIImage.SymbolWeight`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIImage.SymbolWeight"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiImageSymbolWeight(pub isize);

impl UiImageSymbolWeight {
    /// `UIKit.UIImage.SymbolWeight.unspecified`.
    pub const UNSPECIFIED: UiImageSymbolWeight = UiImageSymbolWeight(0);

    /// `UIKit.UIImage.SymbolWeight.ultraLight`.
    pub const ULTRA_LIGHT: UiImageSymbolWeight = UiImageSymbolWeight(1);

    /// `UIKit.UIImage.SymbolWeight.thin`.
    pub const THIN: UiImageSymbolWeight = UiImageSymbolWeight(2);

    /// `UIKit.UIImage.SymbolWeight.light`.
    pub const LIGHT: UiImageSymbolWeight = UiImageSymbolWeight(3);

    /// `UIKit.UIImage.SymbolWeight.regular`.
    pub const REGULAR: UiImageSymbolWeight = UiImageSymbolWeight(4);

    /// `UIKit.UIImage.SymbolWeight.medium`.
    pub const MEDIUM: UiImageSymbolWeight = UiImageSymbolWeight(5);

    /// `UIKit.UIImage.SymbolWeight.semibold`.
    pub const SEMIBOLD: UiImageSymbolWeight = UiImageSymbolWeight(6);

    /// `UIKit.UIImage.SymbolWeight.bold`.
    pub const BOLD: UiImageSymbolWeight = UiImageSymbolWeight(7);

    /// `UIKit.UIImage.SymbolWeight.heavy`.
    pub const HEAVY: UiImageSymbolWeight = UiImageSymbolWeight(8);

    /// `UIKit.UIImage.SymbolWeight.black`.
    pub const BLACK: UiImageSymbolWeight = UiImageSymbolWeight(9);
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
