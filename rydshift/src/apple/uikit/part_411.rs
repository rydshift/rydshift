// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewHeaderFooterView {
    /// `UIKit.UITableViewHeaderFooterView.contentConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentConfiguration"))]
    pub fn content_configuration(&self) -> Option<AnyUiContentConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewHeaderFooterView.contentConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentConfiguration", set))]
    pub fn set_content_configuration(&self, value: Option<&AnyUiContentConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.defaultContentConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "defaultContentConfiguration()")
    )]
    pub fn default_content_configuration(&self) -> UiListContentConfiguration {
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.configurationState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configurationState"))]
    pub fn configuration_state(&self) -> UiViewConfigurationState {
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.updateConfiguration(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateConfiguration(using:)"))]
    pub fn update_configuration(&self, state: &UiViewConfigurationState) {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.backgroundConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundConfiguration"))]
    pub fn background_configuration(&self) -> Option<UiBackgroundConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewHeaderFooterView.backgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundConfiguration", set)
    )]
    pub fn set_background_configuration(&self, value: Option<&UiBackgroundConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.defaultBackgroundConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "defaultBackgroundConfiguration()")
    )]
    pub fn default_background_configuration(&self) -> UiBackgroundConfiguration {
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.init(reuseIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(reuseIdentifier:)"))]
    pub fn with_reuse_identifier(
        main: MainThread,
        reuse_identifier: Option<&str>,
    ) -> UiTableViewHeaderFooterView {
        let _ = reuse_identifier;
        main.never()
    }

    /// `UIKit.UITableViewHeaderFooterView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTableViewHeaderFooterView> {
        let _ = coder;
        main.never()
    }
}

impl UiTableViewHeaderFooterView {
    /// `UIKit.UITableViewHeaderFooterView.setNeedsUpdateConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateConfiguration()")
    )]
    pub fn set_needs_update_configuration(&self) {
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.automaticallyUpdatesContentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesContentConfiguration")
    )]
    pub fn automatically_updates_content_configuration(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewHeaderFooterView.automaticallyUpdatesContentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesContentConfiguration", set)
    )]
    pub fn set_automatically_updates_content_configuration(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView"))]
    pub fn content_view(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.automaticallyUpdatesBackgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesBackgroundConfiguration")
    )]
    pub fn automatically_updates_background_configuration(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewHeaderFooterView.automaticallyUpdatesBackgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesBackgroundConfiguration", set)
    )]
    pub fn set_automatically_updates_background_configuration(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView"))]
    pub fn background_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewHeaderFooterView.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView", set))]
    pub fn set_background_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.reuseIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reuseIdentifier"))]
    pub fn reuse_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.prepareForReuse()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareForReuse()"))]
    pub fn prepare_for_reuse(&self) {
        match self.absent {}
    }
}

impl UiTableViewHeaderFooterView {
    /// `UIKit.UITableViewHeaderFooterView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiTableViewHeaderFooterView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UITableViewHeaderFooterView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTableViewHeaderFooterView {
        main.never()
    }
}

/// `UIKit.UITableViewPlaceholder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITableViewPlaceholder", main_actor)
)]
pub struct UiTableViewPlaceholder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTableViewPlaceholder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTableViewPlaceholder {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITableViewPlaceholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTableViewPlaceholder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTableViewPlaceholder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTableViewPlaceholder {
    /// `UIKit.UITableViewPlaceholder.init(insertionIndexPath:reuseIdentifier:rowHeight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(insertionIndexPath:reuseIdentifier:rowHeight:)")
    )]
    pub fn with_insertion_index_path_reuse_identifier_row_height(
        main: MainThread,
        insertion_index_path: &IndexPath,
        reuse_identifier: &str,
        row_height: f64,
    ) -> UiTableViewPlaceholder {
        let _ = (insertion_index_path, reuse_identifier, row_height);
        main.never()
    }
}
