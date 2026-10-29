// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCloudSharingController {
    /// `UIKit.UICloudSharingController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiCloudSharingControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UICloudSharingController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiCloudSharingControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICloudSharingController.availablePermissions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availablePermissions"))]
    pub fn available_permissions(&self) -> UiCloudSharingControllerPermissionOptions {
        match self.absent {}
    }

    /// Sets `UIKit.UICloudSharingController.availablePermissions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availablePermissions", set))]
    pub fn set_available_permissions(&self, value: UiCloudSharingControllerPermissionOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICloudSharingController.activityItemSource()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activityItemSource()"))]
    pub fn activity_item_source(&self) -> AnyUiActivityItemSource {
        match self.absent {}
    }

    /// `UIKit.UICloudSharingController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiCloudSharingController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UICloudSharingController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCloudSharingController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICloudSharingController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCloudSharingController {
        main.never()
    }
}

/// `any UIKit.UICloudSharingControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICloudSharingControllerDelegate", main_actor)
)]
pub struct AnyUiCloudSharingControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCloudSharingControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCloudSharingControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCloudSharingControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UICloudSharingController.PermissionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UICloudSharingController.PermissionOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCloudSharingControllerPermissionOptions(pub usize);

impl std::ops::BitOr for UiCloudSharingControllerPermissionOptions {
    type Output = UiCloudSharingControllerPermissionOptions;

    fn bitor(
        self,
        other: UiCloudSharingControllerPermissionOptions,
    ) -> UiCloudSharingControllerPermissionOptions {
        UiCloudSharingControllerPermissionOptions(self.0 | other.0)
    }
}

impl UiCloudSharingControllerPermissionOptions {
    /// `UIKit.UICloudSharingController.PermissionOptions.allowPublic`.
    pub const ALLOW_PUBLIC: UiCloudSharingControllerPermissionOptions =
        UiCloudSharingControllerPermissionOptions(1);

    /// `UIKit.UICloudSharingController.PermissionOptions.allowPrivate`.
    pub const ALLOW_PRIVATE: UiCloudSharingControllerPermissionOptions =
        UiCloudSharingControllerPermissionOptions(2);

    /// `UIKit.UICloudSharingController.PermissionOptions.allowReadOnly`.
    pub const ALLOW_READ_ONLY: UiCloudSharingControllerPermissionOptions =
        UiCloudSharingControllerPermissionOptions(4);

    /// `UIKit.UICloudSharingController.PermissionOptions.allowReadWrite`.
    pub const ALLOW_READ_WRITE: UiCloudSharingControllerPermissionOptions =
        UiCloudSharingControllerPermissionOptions(8);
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
