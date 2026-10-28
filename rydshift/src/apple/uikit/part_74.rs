// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBarItem {
    /// `UIKit.UIBarItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiBarItem {
        main.never()
    }

    /// `UIKit.UIBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiBarItem> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.landscapeImagePhone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "landscapeImagePhone"))]
    pub fn landscape_image_phone(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.landscapeImagePhone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "landscapeImagePhone", set))]
    pub fn set_landscape_image_phone(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiBarItem {
    /// `UIKit.UIBarItem.largeContentSizeImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "largeContentSizeImage"))]
    pub fn large_content_size_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.largeContentSizeImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "largeContentSizeImage", set)
    )]
    pub fn set_large_content_size_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.imageInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageInsets"))]
    pub fn image_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.imageInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageInsets", set))]
    pub fn set_image_insets(&self, value: &UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.landscapeImagePhoneInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "landscapeImagePhoneInsets"))]
    pub fn landscape_image_phone_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.landscapeImagePhoneInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "landscapeImagePhoneInsets", set)
    )]
    pub fn set_landscape_image_phone_insets(&self, value: &UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.largeContentSizeImageInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "largeContentSizeImageInsets")
    )]
    pub fn large_content_size_image_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.largeContentSizeImageInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "largeContentSizeImageInsets", set)
    )]
    pub fn set_large_content_size_image_insets(&self, value: &UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag"))]
    pub fn tag(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag", set))]
    pub fn set_tag(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}

impl UiBarItem {
    /// `UIKit.UIBarItem.accessibilityIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityIdentifier"))]
    pub fn accessibility_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarItem.accessibilityIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIdentifier", set)
    )]
    pub fn set_accessibility_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarItem.appearance()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "appearance()"))]
    pub fn appearance(main: MainThread) -> UiBarItem {
        main.never()
    }

    /// `UIKit.UIBarItem.appearance(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "appearance(for:)"))]
    pub fn appearance_for(main: MainThread, trait_: &UiTraitCollection) -> UiBarItem {
        let _ = trait_;
        main.never()
    }

    /// `UIKit.UIBarItem.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `UIKit.UIBarMetrics`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIBarMetrics"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiBarMetrics {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "compact"))]
    Compact,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "defaultPrompt"))]
    DefaultPrompt,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "compactPrompt"))]
    CompactPrompt,
}

/// `UIKit.UIBarPosition`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIBarPosition"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiBarPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "any"))]
    Any,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topAttached"))]
    TopAttached,
}

/// `UIKit.UIBarStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIBarStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiBarStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "black"))]
    Black,
}
