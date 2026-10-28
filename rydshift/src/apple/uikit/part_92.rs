// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiButton {
    /// `UIKit.UIButton.image(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "image(for:)"))]
    pub fn image(&self, state: UiControlState) -> Option<UiImage> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIButton.backgroundImage(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "backgroundImage(for:)"))]
    pub fn background_image(&self, state: UiControlState) -> Option<UiImage> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIButton.preferredSymbolConfigurationForImage(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "preferredSymbolConfigurationForImage(in:)")
    )]
    pub fn preferred_symbol_configuration_for_image(
        &self,
        state: UiControlState,
    ) -> Option<UiImageSymbolConfiguration> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIButton.attributedTitle(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attributedTitle(for:)"))]
    pub fn attributed_title(&self, state: UiControlState) -> Option<NsAttributedString> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIButton.currentTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentTitle"))]
    pub fn current_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIButton.currentTitleColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentTitleColor"))]
    pub fn current_title_color(&self) -> UiColor {
        match self.absent {}
    }

    /// `UIKit.UIButton.currentTitleShadowColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentTitleShadowColor"))]
    pub fn current_title_shadow_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// `UIKit.UIButton.currentImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentImage"))]
    pub fn current_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// `UIKit.UIButton.currentBackgroundImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentBackgroundImage"))]
    pub fn current_background_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// `UIKit.UIButton.currentPreferredSymbolConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "currentPreferredSymbolConfiguration")
    )]
    pub fn current_preferred_symbol_configuration(&self) -> Option<UiImageSymbolConfiguration> {
        match self.absent {}
    }
}

impl UiButton {
    /// `UIKit.UIButton.currentAttributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentAttributedTitle"))]
    pub fn current_attributed_title(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// `UIKit.UIButton.titleLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleLabel"))]
    pub fn title_label(&self) -> Option<UiLabel> {
        match self.absent {}
    }

    /// `UIKit.UIButton.imageView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageView"))]
    pub fn image_view(&self) -> Option<UiImageView> {
        match self.absent {}
    }

    /// `UIKit.UIButton.subtitleLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitleLabel"))]
    pub fn subtitle_label(&self) -> Option<UiLabel> {
        match self.absent {}
    }

    /// `UIKit.UIButton.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiButton {
        main.never()
    }

    /// `UIKit.UIButton.adjustsImageSizeForAccessibilityContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsImageSizeForAccessibilityContentSizeCategory")
    )]
    pub fn adjusts_image_size_for_accessibility_content_size_category(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIButton.adjustsImageSizeForAccessibilityContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "adjustsImageSizeForAccessibilityContentSizeCategory",
            set
        )
    )]
    pub fn set_adjusts_image_size_for_accessibility_content_size_category(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIButton.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIButton.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIButton.ButtonType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIButton.ButtonType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiButtonButtonType(pub isize);

impl UiButtonButtonType {
    /// `UIKit.UIButton.ButtonType.custom`.
    pub const CUSTOM: UiButtonButtonType = UiButtonButtonType(0);

    /// `UIKit.UIButton.ButtonType.system`.
    pub const SYSTEM: UiButtonButtonType = UiButtonButtonType(1);

    /// `UIKit.UIButton.ButtonType.detailDisclosure`.
    pub const DETAIL_DISCLOSURE: UiButtonButtonType = UiButtonButtonType(2);

    /// `UIKit.UIButton.ButtonType.infoLight`.
    pub const INFO_LIGHT: UiButtonButtonType = UiButtonButtonType(3);

    /// `UIKit.UIButton.ButtonType.infoDark`.
    pub const INFO_DARK: UiButtonButtonType = UiButtonButtonType(4);

    /// `UIKit.UIButton.ButtonType.contactAdd`.
    pub const CONTACT_ADD: UiButtonButtonType = UiButtonButtonType(5);

    /// `UIKit.UIButton.ButtonType.close`.
    pub const CLOSE: UiButtonButtonType = UiButtonButtonType(7);
}

/// `UIKit.UIButton.Configuration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIButton.Configuration")
)]
pub struct UiButtonConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiButtonConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
