// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICellConfigurationState.DropState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICellConfigurationState.DropState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCellConfigurationStateDropState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "notTargeted"))]
    NotTargeted,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "targeted"))]
    Targeted,
}

/// `UIKit.UICloudSharingController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICloudSharingController", main_actor)
)]
pub struct UiCloudSharingController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCloudSharingController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCloudSharingController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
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

    /// The value, where `object` is a `UIKit.UICloudSharingController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCloudSharingController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCloudSharingController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCloudSharingController {
    /// `UIKit.UICloudSharingController.availablePermissions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availablePermissions"))]
    pub fn available_permissions(&self) -> UiCloudSharingControllerPermissionOptions {
        match self.absent {}
    }

    /// Sets `UIKit.UICloudSharingController.availablePermissions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availablePermissions", set))]
    pub fn set_available_permissions(&self, value: &UiCloudSharingControllerPermissionOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICloudSharingController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCloudSharingController {
        main.never()
    }
}

/// `UIKit.UICloudSharingController.PermissionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICloudSharingController.PermissionOptions")
)]
pub struct UiCloudSharingControllerPermissionOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiCloudSharingControllerPermissionOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCloudSharingControllerPermissionOptions {
    /// `UIKit.UICloudSharingController.PermissionOptions.allowPublic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowPublic", main_actor)
    )]
    pub fn allow_public(main: MainThread) -> UiCloudSharingControllerPermissionOptions {
        main.never()
    }

    /// `UIKit.UICloudSharingController.PermissionOptions.allowPrivate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowPrivate", main_actor)
    )]
    pub fn allow_private(main: MainThread) -> UiCloudSharingControllerPermissionOptions {
        main.never()
    }

    /// `UIKit.UICloudSharingController.PermissionOptions.allowReadOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowReadOnly", main_actor)
    )]
    pub fn allow_read_only(main: MainThread) -> UiCloudSharingControllerPermissionOptions {
        main.never()
    }

    /// `UIKit.UICloudSharingController.PermissionOptions.allowReadWrite`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowReadWrite", main_actor)
    )]
    pub fn allow_read_write(main: MainThread) -> UiCloudSharingControllerPermissionOptions {
        main.never()
    }
}

/// `UIKit.UICollectionLayoutListConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICollectionLayoutListConfiguration")
)]
pub struct UiCollectionLayoutListConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiCollectionLayoutListConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCollectionLayoutListConfiguration {
    /// `UIKit.UICollectionLayoutListConfiguration.init(appearance:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(appearance:)"))]
    pub fn with_appearance(
        platform: Platform,
        appearance: UiCollectionLayoutListConfigurationAppearance,
    ) -> UiCollectionLayoutListConfiguration {
        let _ = appearance;
        platform.never()
    }

    /// `UIKit.UICollectionLayoutListConfiguration.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance"))]
    pub fn appearance(&self) -> UiCollectionLayoutListConfigurationAppearance {
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutListConfiguration.showsSeparators`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsSeparators"))]
    pub fn shows_separators(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutListConfiguration.showsSeparators`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsSeparators", set))]
    pub fn set_shows_separators(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutListConfiguration.separatorConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorConfiguration"))]
    pub fn separator_configuration(&self) -> UiListSeparatorConfiguration {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutListConfiguration.separatorConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "separatorConfiguration", set)
    )]
    pub fn set_separator_configuration(&mut self, value: &UiListSeparatorConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutListConfiguration.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutListConfiguration.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutListConfiguration.headerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerMode"))]
    pub fn header_mode(&self) -> UiCollectionLayoutListConfigurationHeaderMode {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutListConfiguration.headerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerMode", set))]
    pub fn set_header_mode(&mut self, value: UiCollectionLayoutListConfigurationHeaderMode) {
        let _ = value;
        match self.absent {}
    }
}
