// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiButton {
    /// `UIKit.UIButton.init(configuration:primaryAction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(configuration:primaryAction:)")
    )]
    pub fn with_configuration_primary_action(
        main: MainThread,
        configuration: &UiButtonConfiguration,
        primary_action: Option<&UiAction>,
    ) -> UiButton {
        let _ = (configuration, primary_action);
        main.never()
    }

    /// `UIKit.UIButton.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> Option<UiButtonConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UIButton.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration", set))]
    pub fn set_configuration(&self, value: Option<&UiButtonConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIButton.init(type:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:primaryAction:)"))]
    pub fn with_type_primary_action(
        main: MainThread,
        button_type: UiButtonButtonType,
        primary_action: Option<&UiAction>,
    ) -> UiButton {
        let _ = (button_type, primary_action);
        main.never()
    }

    /// `UIKit.UIButton.behavioralStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behavioralStyle"))]
    pub fn behavioral_style(&self) -> UiBehavioralStyle {
        match self.absent {}
    }

    /// `UIKit.UIButton.preferredBehavioralStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredBehavioralStyle"))]
    pub fn preferred_behavioral_style(&self) -> UiBehavioralStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIButton.preferredBehavioralStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredBehavioralStyle", set)
    )]
    pub fn set_preferred_behavioral_style(&self, value: UiBehavioralStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIButton.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiButton {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIButton.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiButton> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIButton.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiButton {
        let _ = (frame, primary_action);
        main.never()
    }
}

impl UiButton {
    /// `UIKit.UIButton.init(type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:)"))]
    pub fn with_type(main: MainThread, button_type: UiButtonButtonType) -> UiButton {
        let _ = button_type;
        main.never()
    }

    /// `UIKit.UIButton.setNeedsUpdateConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateConfiguration()")
    )]
    pub fn set_needs_update_configuration(&self) {
        match self.absent {}
    }

    /// `UIKit.UIButton.updateConfiguration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateConfiguration()"))]
    pub fn update_configuration(&self) {
        match self.absent {}
    }

    /// `UIKit.UIButton.automaticallyUpdatesConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesConfiguration")
    )]
    pub fn automatically_updates_configuration(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIButton.automaticallyUpdatesConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesConfiguration", set)
    )]
    pub fn set_automatically_updates_configuration(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIButton.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIButton.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIButton.buttonType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonType"))]
    pub fn button_type(&self) -> UiButtonButtonType {
        match self.absent {}
    }

    /// `UIKit.UIButton.isHovered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHovered"))]
    pub fn is_hovered(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIButton.isHeld`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHeld"))]
    pub fn is_held(&self) -> bool {
        match self.absent {}
    }
}
