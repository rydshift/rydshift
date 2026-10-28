// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIApplicationDelegate`, which a type conforms to through an adapter: `AnyUiApplicationDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIApplicationDelegate")
)]
pub trait UiApplicationDelegate: Sized + 'static {
    optional_requirement!("application(_:configurationForConnecting:options:)" fn application_configuration_for_connecting_options(&self, main: MainThread, application: UiApplication, connecting_scene_session: UiSceneSession, options: UiSceneConnectionOptions) -> UiSceneConfiguration);
    optional_requirement!("application(_:didDecodeRestorableStateWith:)" fn application_did_decode_restorable_state_with(&self, main: MainThread, application: UiApplication, coder: NsCoder));
    optional_requirement!("applicationDidEnterBackground(_:)" fn application_did_enter_background(&self, main: MainThread, application: UiApplication));
    optional_requirement!("applicationDidFinishLaunching(_:)" fn application_did_finish_launching(&self, main: MainThread, application: UiApplication));
    optional_requirement!("applicationDidReceiveMemoryWarning(_:)" fn application_did_receive_memory_warning(&self, main: MainThread, application: UiApplication));
    optional_requirement!("application(_:didRegisterForRemoteNotificationsWithDeviceToken:)" fn application_did_register_for_remote_notifications_with_device_token(&self, main: MainThread, application: UiApplication, device_token: Vec<u8>));
    optional_requirement!("applicationProtectedDataDidBecomeAvailable(_:)" fn application_protected_data_did_become_available(&self, main: MainThread, application: UiApplication));
    optional_requirement!("applicationProtectedDataWillBecomeUnavailable(_:)" fn application_protected_data_will_become_unavailable(&self, main: MainThread, application: UiApplication));
    optional_requirement!("application(_:shouldAllowExtensionPointIdentifier:)" fn application_should_allow_extension_point_identifier(&self, main: MainThread, application: UiApplication, extension_point_identifier: UiApplicationExtensionPointIdentifier) -> bool);
    optional_requirement!("applicationShouldAutomaticallyLocalizeKeyCommands(_:)" fn application_should_automatically_localize_key_commands(&self, main: MainThread, application: UiApplication) -> bool);
    optional_requirement!("applicationShouldRequestHealthAuthorization(_:)" fn application_should_request_health_authorization(&self, main: MainThread, application: UiApplication));
    optional_requirement!("application(_:shouldRestoreSecureApplicationState:)" fn application_should_restore_secure_application_state(&self, main: MainThread, application: UiApplication, coder: NsCoder) -> bool);
    optional_requirement!("application(_:shouldSaveSecureApplicationState:)" fn application_should_save_secure_application_state(&self, main: MainThread, application: UiApplication, coder: NsCoder) -> bool);
    optional_requirement!("applicationSignificantTimeChange(_:)" fn application_significant_time_change(&self, main: MainThread, application: UiApplication));
    optional_requirement!("application(_:supportedInterfaceOrientationsFor:)" fn application_supported_interface_orientations_for(&self, main: MainThread, application: UiApplication, window: Option<UiWindow>) -> UiInterfaceOrientationMask);
    optional_requirement!("application(_:viewControllerWithRestorationIdentifierPath:coder:)" fn application_view_controller_with_restoration_identifier_path_coder(&self, main: MainThread, application: UiApplication, identifier_components: Vec<String>, coder: NsCoder) -> Option<UiViewController>);
    optional_requirement!("application(_:willEncodeRestorableStateWith:)" fn application_will_encode_restorable_state_with(&self, main: MainThread, application: UiApplication, coder: NsCoder));
    optional_requirement!("applicationWillTerminate(_:)" fn application_will_terminate(&self, main: MainThread, application: UiApplication));
}

/// `UIKit.UIApplication.ExtensionPointIdentifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIApplication.ExtensionPointIdentifier")
)]
pub struct UiApplicationExtensionPointIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for UiApplicationExtensionPointIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiApplicationExtensionPointIdentifier {
    /// `UIKit.UIApplication.ExtensionPointIdentifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(
        main: MainThread,
        raw_value: &str,
    ) -> UiApplicationExtensionPointIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIApplication.ExtensionPointIdentifier.keyboard`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboard", main_actor)
    )]
    pub fn keyboard(main: MainThread) -> UiApplicationExtensionPointIdentifier {
        main.never()
    }
}

/// `UIKit.UIApplication.LaunchOptionsKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIApplication.LaunchOptionsKey")
)]
pub struct UiApplicationLaunchOptionsKey {
    pub(crate) absent: Absent,
}

impl Clone for UiApplicationLaunchOptionsKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiApplicationLaunchOptionsKey {
    /// `UIKit.UIApplication.LaunchOptionsKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> UiApplicationLaunchOptionsKey {
        let _ = raw_value;
        main.never()
    }
}

/// `UIKit.UIApplication.OpenExternalURLOptionsKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIApplication.OpenExternalURLOptionsKey")
)]
pub struct UiApplicationOpenExternalUrlOptionsKey {
    pub(crate) absent: Absent,
}

impl Clone for UiApplicationOpenExternalUrlOptionsKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiApplicationOpenExternalUrlOptionsKey {
    /// `UIKit.UIApplication.OpenExternalURLOptionsKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(
        main: MainThread,
        raw_value: &str,
    ) -> UiApplicationOpenExternalUrlOptionsKey {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIApplication.OpenExternalURLOptionsKey.universalLinksOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "universalLinksOnly", main_actor)
    )]
    pub fn universal_links_only(main: MainThread) -> UiApplicationOpenExternalUrlOptionsKey {
        main.never()
    }

    /// `UIKit.UIApplication.OpenExternalURLOptionsKey.eventAttribution`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "eventAttribution", main_actor)
    )]
    pub fn event_attribution(main: MainThread) -> UiApplicationOpenExternalUrlOptionsKey {
        main.never()
    }
}
