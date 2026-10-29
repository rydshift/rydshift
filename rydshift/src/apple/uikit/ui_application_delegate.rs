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
    /// `UIKit.UIApplicationDelegate.application(_:configurationForConnecting:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:configurationForConnecting:options:)")
    )]
    fn application_configuration_for_connecting_options(
        &self,
        main: MainThread,
        application: UiApplication,
        connecting_scene_session: UiSceneSession,
        options: UiSceneConnectionOptions,
    ) -> UiSceneConfiguration {
        let _ = (application, connecting_scene_session, options);
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.application(_:didDecodeRestorableStateWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:didDecodeRestorableStateWith:)")
    )]
    fn application_did_decode_restorable_state_with(
        &self,
        main: MainThread,
        application: UiApplication,
        coder: NsCoder,
    ) {
        let _ = (application, coder);
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.applicationDidEnterBackground(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationDidEnterBackground(_:)")
    )]
    fn application_did_enter_background(&self, main: MainThread, application: UiApplication) {
        let _ = application;
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.applicationDidFinishLaunching(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationDidFinishLaunching(_:)")
    )]
    fn application_did_finish_launching(&self, main: MainThread, application: UiApplication) {
        let _ = application;
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.applicationDidReceiveMemoryWarning(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationDidReceiveMemoryWarning(_:)")
    )]
    fn application_did_receive_memory_warning(&self, main: MainThread, application: UiApplication) {
        let _ = application;
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.application(_:didRegisterForRemoteNotificationsWithDeviceToken:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "application(_:didRegisterForRemoteNotificationsWithDeviceToken:)"
        )
    )]
    fn application_did_register_for_remote_notifications_with_device_token(
        &self,
        main: MainThread,
        application: UiApplication,
        device_token: Vec<u8>,
    ) {
        let _ = (application, device_token);
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.applicationProtectedDataDidBecomeAvailable(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationProtectedDataDidBecomeAvailable(_:)")
    )]
    fn application_protected_data_did_become_available(
        &self,
        main: MainThread,
        application: UiApplication,
    ) {
        let _ = application;
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.applicationProtectedDataWillBecomeUnavailable(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationProtectedDataWillBecomeUnavailable(_:)")
    )]
    fn application_protected_data_will_become_unavailable(
        &self,
        main: MainThread,
        application: UiApplication,
    ) {
        let _ = application;
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.application(_:shouldAllowExtensionPointIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:shouldAllowExtensionPointIdentifier:)")
    )]
    fn application_should_allow_extension_point_identifier(
        &self,
        main: MainThread,
        application: UiApplication,
        extension_point_identifier: UiApplicationExtensionPointIdentifier,
    ) -> bool {
        let _ = (application, extension_point_identifier);
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.applicationShouldAutomaticallyLocalizeKeyCommands(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "applicationShouldAutomaticallyLocalizeKeyCommands(_:)"
        )
    )]
    fn application_should_automatically_localize_key_commands(
        &self,
        main: MainThread,
        application: UiApplication,
    ) -> bool {
        let _ = application;
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.applicationShouldRequestHealthAuthorization(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationShouldRequestHealthAuthorization(_:)")
    )]
    fn application_should_request_health_authorization(
        &self,
        main: MainThread,
        application: UiApplication,
    ) {
        let _ = application;
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.application(_:shouldRestoreSecureApplicationState:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:shouldRestoreSecureApplicationState:)")
    )]
    fn application_should_restore_secure_application_state(
        &self,
        main: MainThread,
        application: UiApplication,
        coder: NsCoder,
    ) -> bool {
        let _ = (application, coder);
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.application(_:shouldSaveSecureApplicationState:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:shouldSaveSecureApplicationState:)")
    )]
    fn application_should_save_secure_application_state(
        &self,
        main: MainThread,
        application: UiApplication,
        coder: NsCoder,
    ) -> bool {
        let _ = (application, coder);
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.applicationSignificantTimeChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationSignificantTimeChange(_:)")
    )]
    fn application_significant_time_change(&self, main: MainThread, application: UiApplication) {
        let _ = application;
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.application(_:supportedInterfaceOrientationsFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:supportedInterfaceOrientationsFor:)")
    )]
    fn application_supported_interface_orientations_for(
        &self,
        main: MainThread,
        application: UiApplication,
        window: Option<UiWindow>,
    ) -> UiInterfaceOrientationMask {
        let _ = (application, window);
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.application(_:viewControllerWithRestorationIdentifierPath:coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "application(_:viewControllerWithRestorationIdentifierPath:coder:)"
        )
    )]
    fn application_view_controller_with_restoration_identifier_path_coder(
        &self,
        main: MainThread,
        application: UiApplication,
        identifier_components: Vec<String>,
        coder: NsCoder,
    ) -> Option<UiViewController> {
        let _ = (application, identifier_components, coder);
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.application(_:willEncodeRestorableStateWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:willEncodeRestorableStateWith:)")
    )]
    fn application_will_encode_restorable_state_with(
        &self,
        main: MainThread,
        application: UiApplication,
        coder: NsCoder,
    ) {
        let _ = (application, coder);
        main.never()
    }

    /// `UIKit.UIApplicationDelegate.applicationWillTerminate(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationWillTerminate(_:)")
    )]
    fn application_will_terminate(&self, main: MainThread, application: UiApplication) {
        let _ = application;
        main.never()
    }
}
