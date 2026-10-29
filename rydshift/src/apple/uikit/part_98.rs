// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiButtonConfiguration {
    /// `UIKit.UIButton.Configuration.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue", main_actor))]
    pub fn hash_value(&self, main: MainThread) -> isize {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.titleLineBreakMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titleLineBreakMode", main_actor)
    )]
    pub fn title_line_break_mode(&self, main: MainThread) -> NsLineBreakMode {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.titleLineBreakMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titleLineBreakMode", set, main_actor)
    )]
    pub fn set_title_line_break_mode(&mut self, main: MainThread, value: NsLineBreakMode) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.subtitleLineBreakMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "subtitleLineBreakMode", main_actor)
    )]
    pub fn subtitle_line_break_mode(&self, main: MainThread) -> NsLineBreakMode {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.subtitleLineBreakMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "subtitleLineBreakMode", set, main_actor)
    )]
    pub fn set_subtitle_line_break_mode(&mut self, main: MainThread, value: NsLineBreakMode) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.imageReservation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "imageReservation", main_actor)
    )]
    pub fn image_reservation(&self, main: MainThread) -> f64 {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.imageReservation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "imageReservation", set, main_actor)
    )]
    pub fn set_image_reservation(&mut self, main: MainThread, value: f64) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.glass()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "glass()",
            main_actor,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn glass(main: MainThread, since: SinceIos26_0Catalyst26_0) -> UiButtonConfiguration {
        let _ = since;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.prominentGlass()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "prominentGlass()",
            main_actor,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn prominent_glass(
        main: MainThread,
        since: SinceIos26_0Catalyst26_0,
    ) -> UiButtonConfiguration {
        let _ = since;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.clearGlass()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "clearGlass()",
            main_actor,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn clear_glass(main: MainThread, since: SinceIos26_0Catalyst26_0) -> UiButtonConfiguration {
        let _ = since;
        main.never()
    }
}

impl UiButtonConfiguration {
    /// `UIKit.UIButton.Configuration.prominentClearGlass()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "prominentClearGlass()",
            main_actor,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn prominent_clear_glass(
        main: MainThread,
        since: SinceIos26_0Catalyst26_0,
    ) -> UiButtonConfiguration {
        let _ = since;
        main.never()
    }
}

/// `UIKit.UIButton.Configuration.CornerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIButton.Configuration.CornerStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiButtonConfigurationCornerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fixed"))]
    Fixed,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dynamic"))]
    Dynamic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "capsule"))]
    Capsule,
}

/// `UIKit.UIButton.Configuration.Indicator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIButton.Configuration.Indicator")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiButtonConfigurationIndicator {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "popup"))]
    Popup,
}

/// `UIKit.UIButton.Configuration.MacIdiomStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIButton.Configuration.MacIdiomStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiButtonConfigurationMacIdiomStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bordered"))]
    Bordered,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "borderless"))]
    Borderless,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "borderlessTinted"))]
    BorderlessTinted,
}

/// `UIKit.UIButton.Configuration.Size`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIButton.Configuration.Size")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiButtonConfigurationSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "mini"))]
    Mini,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
}

/// `UIKit.UIButton.Configuration.TitleAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIButton.Configuration.TitleAlignment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiButtonConfigurationTitleAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
}

/// `UIKit.UIButton.Role`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIButton.Role"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiButtonRole(pub isize);

impl UiButtonRole {
    /// `UIKit.UIButton.Role.normal`.
    pub const NORMAL: UiButtonRole = UiButtonRole(0);

    /// `UIKit.UIButton.Role.primary`.
    pub const PRIMARY: UiButtonRole = UiButtonRole(1);

    /// `UIKit.UIButton.Role.cancel`.
    pub const CANCEL: UiButtonRole = UiButtonRole(2);

    /// `UIKit.UIButton.Role.destructive`.
    pub const DESTRUCTIVE: UiButtonRole = UiButtonRole(3);
}
