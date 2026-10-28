// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiButtonConfiguration {
    /// `UIKit.UIButton.Configuration.imagePlacement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "imagePlacement", main_actor)
    )]
    pub fn image_placement(&self, main: MainThread) -> NsDirectionalRectEdge {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.imagePlacement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "imagePlacement", set, main_actor)
    )]
    pub fn set_image_placement(&mut self, main: MainThread, value: &NsDirectionalRectEdge) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.imagePadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePadding", main_actor))]
    pub fn image_padding(&self, main: MainThread) -> f64 {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.imagePadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "imagePadding", set, main_actor)
    )]
    pub fn set_image_padding(&mut self, main: MainThread, value: f64) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.titlePadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titlePadding", main_actor))]
    pub fn title_padding(&self, main: MainThread) -> f64 {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.titlePadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlePadding", set, main_actor)
    )]
    pub fn set_title_padding(&mut self, main: MainThread, value: f64) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.titleAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titleAlignment", main_actor)
    )]
    pub fn title_alignment(&self, main: MainThread) -> UiButtonConfigurationTitleAlignment {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.titleAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titleAlignment", set, main_actor)
    )]
    pub fn set_title_alignment(
        &mut self,
        main: MainThread,
        value: UiButtonConfigurationTitleAlignment,
    ) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.automaticallyUpdateForSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdateForSelection", main_actor)
    )]
    pub fn automatically_update_for_selection(&self, main: MainThread) -> bool {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.automaticallyUpdateForSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdateForSelection", set, main_actor)
    )]
    pub fn set_automatically_update_for_selection(&mut self, main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }
}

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
