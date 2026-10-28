// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITableViewCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITableViewCell", main_actor)
)]
pub struct UiTableViewCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTableViewCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTableViewCell {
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

    /// The value, where `object` is a `UIKit.UITableViewCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTableViewCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTableViewCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTableViewCell {
    /// `UIKit.UITableViewCell.defaultContentConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "defaultContentConfiguration()")
    )]
    pub fn default_content_configuration(&self) -> UiListContentConfiguration {
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.configurationState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configurationState"))]
    pub fn configuration_state(&self) -> UiCellConfigurationState {
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.updateConfiguration(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateConfiguration(using:)"))]
    pub fn update_configuration(&self, state: &UiCellConfigurationState) {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.backgroundConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundConfiguration"))]
    pub fn background_configuration(&self) -> Option<UiBackgroundConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.backgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundConfiguration", set)
    )]
    pub fn set_background_configuration(&self, value: Option<&UiBackgroundConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.defaultBackgroundConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "defaultBackgroundConfiguration()")
    )]
    pub fn default_background_configuration(&self) -> UiBackgroundConfiguration {
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.init(style:reuseIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:reuseIdentifier:)"))]
    pub fn with_style_reuse_identifier(
        main: MainThread,
        style: UiTableViewCellCellStyle,
        reuse_identifier: Option<&str>,
    ) -> UiTableViewCell {
        let _ = (style, reuse_identifier);
        main.never()
    }

    /// `UIKit.UITableViewCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTableViewCell> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITableViewCell.setNeedsUpdateConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateConfiguration()")
    )]
    pub fn set_needs_update_configuration(&self) {
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.automaticallyUpdatesContentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesContentConfiguration")
    )]
    pub fn automatically_updates_content_configuration(&self) -> bool {
        match self.absent {}
    }
}

impl UiTableViewCell {
    /// Sets `UIKit.UITableViewCell.automaticallyUpdatesContentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesContentConfiguration", set)
    )]
    pub fn set_automatically_updates_content_configuration(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView"))]
    pub fn content_view(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.automaticallyUpdatesBackgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesBackgroundConfiguration")
    )]
    pub fn automatically_updates_background_configuration(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.automaticallyUpdatesBackgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesBackgroundConfiguration", set)
    )]
    pub fn set_automatically_updates_background_configuration(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView"))]
    pub fn background_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView", set))]
    pub fn set_background_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.selectedBackgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedBackgroundView"))]
    pub fn selected_background_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.selectedBackgroundView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedBackgroundView", set)
    )]
    pub fn set_selected_background_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.multipleSelectionBackgroundView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "multipleSelectionBackgroundView")
    )]
    pub fn multiple_selection_background_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.multipleSelectionBackgroundView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "multipleSelectionBackgroundView", set)
    )]
    pub fn set_multiple_selection_background_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }
}
