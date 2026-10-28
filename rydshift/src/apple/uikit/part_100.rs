// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionView {
    /// `UIKit.UICollectionView.presentationIndexPath(forDataSourceIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationIndexPath(forDataSourceIndexPath:)")
    )]
    pub fn presentation_index_path(
        &self,
        data_source_index_path: Option<&IndexPath>,
    ) -> Option<IndexPath> {
        let _ = data_source_index_path;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.dataSourceIndexPath(forPresentationIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dataSourceIndexPath(forPresentationIndexPath:)")
    )]
    pub fn data_source_index_path(
        &self,
        presentation_index_path: Option<&IndexPath>,
    ) -> Option<IndexPath> {
        let _ = presentation_index_path;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.performUsingPresentationValues(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performUsingPresentationValues(_:)", callback = "during")
    )]
    pub fn perform_using_presentation_values(&self, actions_to_translate: Box<dyn FnMut()>) {
        let _ = actions_to_translate;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICollectionViewCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewCell", main_actor)
)]
pub struct UiCollectionViewCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewCell {
    /// The value as a `UIKit.UICollectionReusableView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_reusable_view(&self) -> UiCollectionReusableView {
        match self.absent {}
    }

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

    /// The value, where `object` is a `UIKit.UICollectionViewCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewCell {
    /// `UIKit.UICollectionViewCell.configurationState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configurationState"))]
    pub fn configuration_state(&self) -> UiCellConfigurationState {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCell.updateConfiguration(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateConfiguration(using:)"))]
    pub fn update_configuration(&self, state: &UiCellConfigurationState) {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCell.backgroundConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundConfiguration"))]
    pub fn background_configuration(&self) -> Option<UiBackgroundConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCell.backgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundConfiguration", set)
    )]
    pub fn set_background_configuration(&self, value: Option<&UiBackgroundConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCell.defaultBackgroundConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "defaultBackgroundConfiguration()")
    )]
    pub fn default_background_configuration(&self) -> UiBackgroundConfiguration {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCell.setNeedsUpdateConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateConfiguration()")
    )]
    pub fn set_needs_update_configuration(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCell.automaticallyUpdatesContentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesContentConfiguration")
    )]
    pub fn automatically_updates_content_configuration(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCell.automaticallyUpdatesContentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesContentConfiguration", set)
    )]
    pub fn set_automatically_updates_content_configuration(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCell.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView"))]
    pub fn content_view(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCell.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected"))]
    pub fn is_selected(&self) -> bool {
        match self.absent {}
    }
}
