// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiImageView {
    /// `UIKit.UIImageView.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.animationImages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationImages"))]
    pub fn animation_images(&self) -> Option<Vec<UiImage>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.animationImages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationImages", set))]
    pub fn set_animation_images(&self, value: Option<&[&UiImage]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.highlightedAnimationImages`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "highlightedAnimationImages")
    )]
    pub fn highlighted_animation_images(&self) -> Option<Vec<UiImage>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.highlightedAnimationImages`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "highlightedAnimationImages", set)
    )]
    pub fn set_highlighted_animation_images(&self, value: Option<&[&UiImage]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.animationDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationDuration"))]
    pub fn animation_duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.animationDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationDuration", set))]
    pub fn set_animation_duration(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.animationRepeatCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationRepeatCount"))]
    pub fn animation_repeat_count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.animationRepeatCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationRepeatCount", set))]
    pub fn set_animation_repeat_count(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}

impl UiImageView {
    /// `UIKit.UIImageView.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.startAnimating()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startAnimating()"))]
    pub fn start_animating(&self) {
        match self.absent {}
    }

    /// `UIKit.UIImageView.stopAnimating()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopAnimating()"))]
    pub fn stop_animating(&self) {
        match self.absent {}
    }

    /// `UIKit.UIImageView.isAnimating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAnimating"))]
    pub fn is_animating(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIImageView.preferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredImageDynamicRange")
    )]
    pub fn preferred_image_dynamic_range(&self) -> UiImageDynamicRange {
        match self.absent {}
    }

    /// Sets `UIKit.UIImageView.preferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredImageDynamicRange", set)
    )]
    pub fn set_preferred_image_dynamic_range(&self, value: UiImageDynamicRange) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIImageView.imageDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageDynamicRange"))]
    pub fn image_dynamic_range(&self) -> UiImageDynamicRange {
        match self.absent {}
    }

    /// `UIKit.UIImageView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiImageView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIImageView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiImageView> {
        let _ = coder;
        main.never()
    }
}

impl UiImageView {
    /// `UIKit.UIImageView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiImageView {
        main.never()
    }
}
