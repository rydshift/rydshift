// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiTableViewCell {
    /// `UIKit.UITableViewCell.reuseIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reuseIdentifier"))]
    pub fn reuse_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.prepareForReuse()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareForReuse()"))]
    pub fn prepare_for_reuse(&self) {
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.selectionStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionStyle"))]
    pub fn selection_style(&self) -> UiTableViewCellSelectionStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.selectionStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionStyle", set))]
    pub fn set_selection_style(&self, value: UiTableViewCellSelectionStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected"))]
    pub fn is_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected", set))]
    pub fn set_is_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.setSelected(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelected(_:animated:)"))]
    pub fn set_selected(&self, selected: bool, animated: bool) {
        let _ = (selected, animated);
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.setHighlighted(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setHighlighted(_:animated:)"))]
    pub fn set_highlighted(&self, highlighted: bool, animated: bool) {
        let _ = (highlighted, animated);
        match self.absent {}
    }
}
