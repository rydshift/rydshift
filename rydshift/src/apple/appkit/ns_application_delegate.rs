// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSApplicationDelegate`, which a type conforms to through an adapter: `AnyNsApplicationDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSApplicationDelegate")
)]
pub trait NsApplicationDelegate: Sized + 'static {
    /// `AppKit.NSApplicationDelegate.application(_:delegateHandlesKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:delegateHandlesKey:)")
    )]
    fn application_delegate_handles_key(
        &self,
        main: MainThread,
        sender: NsApplication,
        key: String,
    ) -> bool {
        let _ = (sender, key);
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationDidBecomeActive(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationDidBecomeActive(_:)")
    )]
    fn application_did_become_active(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationDidChangeOcclusionState(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationDidChangeOcclusionState(_:)")
    )]
    fn application_did_change_occlusion_state(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationDidChangeScreenParameters(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationDidChangeScreenParameters(_:)")
    )]
    fn application_did_change_screen_parameters(
        &self,
        main: MainThread,
        notification: Notification,
    ) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.application(_:didDecodeRestorableState:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:didDecodeRestorableState:)")
    )]
    fn application_did_decode_restorable_state(
        &self,
        main: MainThread,
        app: NsApplication,
        coder: NsCoder,
    ) {
        let _ = (app, coder);
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationDidFinishLaunching(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationDidFinishLaunching(_:)")
    )]
    fn application_did_finish_launching(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationDidHide(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "applicationDidHide(_:)"))]
    fn application_did_hide(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.application(_:didRegisterForRemoteNotificationsWithDeviceToken:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "application(_:didRegisterForRemoteNotificationsWithDeviceToken:)"
        )
    )]
    fn application_did_register_for_remote_notifications_with_device_token(
        &self,
        main: MainThread,
        application: NsApplication,
        device_token: Vec<u8>,
    ) {
        let _ = (application, device_token);
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationDidResignActive(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationDidResignActive(_:)")
    )]
    fn application_did_resign_active(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationDidUnhide(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationDidUnhide(_:)")
    )]
    fn application_did_unhide(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationDidUpdate(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationDidUpdate(_:)")
    )]
    fn application_did_update(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.application(_:didUpdate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:didUpdate:)")
    )]
    fn application_did_update_ns_application_ns_user_activity(
        &self,
        main: MainThread,
        application: NsApplication,
        user_activity: NsUserActivity,
    ) {
        let _ = (application, user_activity);
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationDockMenu(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationDockMenu(_:)")
    )]
    fn application_dock_menu(&self, main: MainThread, sender: NsApplication) -> Option<NsMenu> {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.application(_:open:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "application(_:open:)"))]
    fn application_open(&self, main: MainThread, application: NsApplication, urls: Vec<Url>) {
        let _ = (application, urls);
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.application(_:openFile:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:openFile:)")
    )]
    fn application_open_file(
        &self,
        main: MainThread,
        sender: NsApplication,
        filename: String,
    ) -> bool {
        let _ = (sender, filename);
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.application(_:openFiles:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:openFiles:)")
    )]
    fn application_open_files(
        &self,
        main: MainThread,
        sender: NsApplication,
        filenames: Vec<String>,
    ) {
        let _ = (sender, filenames);
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.application(_:openTempFile:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:openTempFile:)")
    )]
    fn application_open_temp_file(
        &self,
        main: MainThread,
        sender: NsApplication,
        filename: String,
    ) -> bool {
        let _ = (sender, filename);
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationOpenUntitledFile(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationOpenUntitledFile(_:)")
    )]
    fn application_open_untitled_file(&self, main: MainThread, sender: NsApplication) -> bool {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.application(_:printFile:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:printFile:)")
    )]
    fn application_print_file(
        &self,
        main: MainThread,
        sender: NsApplication,
        filename: String,
    ) -> bool {
        let _ = (sender, filename);
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationProtectedDataDidBecomeAvailable(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationProtectedDataDidBecomeAvailable(_:)")
    )]
    fn application_protected_data_did_become_available(
        &self,
        main: MainThread,
        notification: Notification,
    ) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationProtectedDataWillBecomeUnavailable(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationProtectedDataWillBecomeUnavailable(_:)")
    )]
    fn application_protected_data_will_become_unavailable(
        &self,
        main: MainThread,
        notification: Notification,
    ) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationShouldAutomaticallyLocalizeKeyEquivalents(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "applicationShouldAutomaticallyLocalizeKeyEquivalents(_:)"
        )
    )]
    fn application_should_automatically_localize_key_equivalents(
        &self,
        main: MainThread,
        application: NsApplication,
    ) -> bool {
        let _ = application;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationShouldHandleReopen(_:hasVisibleWindows:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationShouldHandleReopen(_:hasVisibleWindows:)")
    )]
    fn application_should_handle_reopen(
        &self,
        main: MainThread,
        sender: NsApplication,
        has_visible_windows: bool,
    ) -> bool {
        let _ = (sender, has_visible_windows);
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationShouldOpenUntitledFile(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationShouldOpenUntitledFile(_:)")
    )]
    fn application_should_open_untitled_file(
        &self,
        main: MainThread,
        sender: NsApplication,
    ) -> bool {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationShouldTerminate(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationShouldTerminate(_:)")
    )]
    fn application_should_terminate(
        &self,
        main: MainThread,
        sender: NsApplication,
    ) -> NsApplicationTerminateReply {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationShouldTerminateAfterLastWindowClosed(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationShouldTerminateAfterLastWindowClosed(_:)")
    )]
    fn application_should_terminate_after_last_window_closed(
        &self,
        main: MainThread,
        sender: NsApplication,
    ) -> bool {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationSupportsSecureRestorableState(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationSupportsSecureRestorableState(_:)")
    )]
    fn application_supports_secure_restorable_state(
        &self,
        main: MainThread,
        app: NsApplication,
    ) -> bool {
        let _ = app;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationWillBecomeActive(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationWillBecomeActive(_:)")
    )]
    fn application_will_become_active(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.application(_:willContinueUserActivityWithType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:willContinueUserActivityWithType:)")
    )]
    fn application_will_continue_user_activity_with_type(
        &self,
        main: MainThread,
        application: NsApplication,
        user_activity_type: String,
    ) -> bool {
        let _ = (application, user_activity_type);
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.application(_:willEncodeRestorableState:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "application(_:willEncodeRestorableState:)")
    )]
    fn application_will_encode_restorable_state(
        &self,
        main: MainThread,
        app: NsApplication,
        coder: NsCoder,
    ) {
        let _ = (app, coder);
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationWillFinishLaunching(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationWillFinishLaunching(_:)")
    )]
    fn application_will_finish_launching(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationWillHide(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationWillHide(_:)")
    )]
    fn application_will_hide(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationWillResignActive(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationWillResignActive(_:)")
    )]
    fn application_will_resign_active(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationWillTerminate(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationWillTerminate(_:)")
    )]
    fn application_will_terminate(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationWillUnhide(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationWillUnhide(_:)")
    )]
    fn application_will_unhide(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSApplicationDelegate.applicationWillUpdate(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationWillUpdate(_:)")
    )]
    fn application_will_update(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }
}
