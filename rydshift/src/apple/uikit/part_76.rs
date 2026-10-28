// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiButton {
    /// `UIKit.UIButton.image(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "image(for:)"))]
    pub fn image(&self, state: &UiControlState) -> Option<UiImage> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIButton.backgroundImage(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "backgroundImage(for:)"))]
    pub fn background_image(&self, state: &UiControlState) -> Option<UiImage> {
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
        state: &UiControlState,
    ) -> Option<UiImageSymbolConfiguration> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIButton.attributedTitle(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attributedTitle(for:)"))]
    pub fn attributed_title(&self, state: &UiControlState) -> Option<NsAttributedString> {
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
}

/// `UIKit.UIButton.ButtonType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIButton.ButtonType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiButtonButtonType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "custom"))]
    Custom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "system"))]
    System,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "detailDisclosure"))]
    DetailDisclosure,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "infoLight"))]
    InfoLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "infoDark"))]
    InfoDark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "contactAdd"))]
    ContactAdd,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "close"))]
    Close,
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

impl UiButtonConfiguration {
    /// `UIKit.UIButton.Configuration.plain()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "plain()", main_actor))]
    pub fn plain(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.tinted()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "tinted()", main_actor))]
    pub fn tinted(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.gray()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "gray()", main_actor))]
    pub fn gray(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.filled()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "filled()", main_actor))]
    pub fn filled(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.borderless()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "borderless()", main_actor)
    )]
    pub fn borderless(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.bordered()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "bordered()", main_actor)
    )]
    pub fn bordered(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.borderedTinted()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "borderedTinted()", main_actor)
    )]
    pub fn bordered_tinted(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.borderedProminent()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "borderedProminent()", main_actor)
    )]
    pub fn bordered_prominent(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.updated(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updated(for:)", main_actor))]
    pub fn updated(&self, main: MainThread, button: &UiButton) -> UiButtonConfiguration {
        let _ = button;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "background", main_actor))]
    pub fn background(&self, main: MainThread) -> UiBackgroundConfiguration {
        main.never()
    }
}
