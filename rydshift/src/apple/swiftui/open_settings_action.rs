// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.OpenSettingsAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.OpenSettingsAction", available = "macOS 15.0")
)]
pub struct OpenSettingsAction {
    pub(crate) absent: Absent,
}

impl Clone for OpenSettingsAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl OpenSettingsAction {
    /// `SwiftUI.OpenSettingsAction.callAsFunction()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "callAsFunction()", main_actor, available = "macOS 15.0")
    )]
    pub fn call_as_function(&self, main: MainThread) {
        main.never()
    }
}

/// `SwiftUI.OpenURLAction`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.OpenURLAction"))]
pub struct OpenUrlAction {
    pub(crate) absent: Absent,
}

impl Clone for OpenUrlAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl OpenUrlAction {
    /// `SwiftUI.OpenURLAction.init(handler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(handler:)", main_actor, callback = "main")
    )]
    pub fn with_handler(
        main: MainThread,
        handler: Box<dyn FnMut(Url) -> OpenUrlActionResult>,
    ) -> OpenUrlAction {
        let _ = handler;
        main.never()
    }

    /// `SwiftUI.OpenURLAction.callAsFunction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "callAsFunction(_:)", main_actor)
    )]
    pub fn call_as_function(&self, main: MainThread, url: &Url) {
        let _ = url;
        main.never()
    }

    /// `SwiftUI.OpenURLAction.callAsFunction(_:prefersInApp:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "callAsFunction(_:prefersInApp:)",
            main_actor,
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn call_as_function_prefers_in_app(
        &self,
        main: MainThread,
        since: Since26_0,
        url: &Url,
        prefers_in_app: bool,
    ) {
        let _ = (since, url, prefers_in_app);
        main.never()
    }

    /// `SwiftUI.OpenURLAction.callAsFunction(_:completion:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "callAsFunction(_:completion:)",
            main_actor,
            callback = "main"
        )
    )]
    pub fn call_as_function_completion(
        &self,
        main: MainThread,
        url: &Url,
        completion: Box<dyn FnMut(bool)>,
    ) {
        let _ = (url, completion);
        main.never()
    }
}

/// `SwiftUI.OpenURLAction.Result`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.OpenURLAction.Result")
)]
pub struct OpenUrlActionResult {
    pub(crate) absent: Absent,
}

impl Clone for OpenUrlActionResult {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl OpenUrlActionResult {
    /// `SwiftUI.OpenURLAction.Result.handled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "handled", main_actor)
    )]
    pub fn handled(main: MainThread) -> OpenUrlActionResult {
        main.never()
    }

    /// `SwiftUI.OpenURLAction.Result.discarded`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "discarded", main_actor)
    )]
    pub fn discarded(main: MainThread) -> OpenUrlActionResult {
        main.never()
    }

    /// `SwiftUI.OpenURLAction.Result.systemAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "systemAction", main_actor)
    )]
    pub fn system_action(main: MainThread) -> OpenUrlActionResult {
        main.never()
    }

    /// `SwiftUI.OpenURLAction.Result.systemAction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "systemAction(_:)", main_actor)
    )]
    pub fn system_action_url(main: MainThread, url: &Url) -> OpenUrlActionResult {
        let _ = url;
        main.never()
    }

    /// `SwiftUI.OpenURLAction.Result.systemAction(_:prefersInApp:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "systemAction(_:prefersInApp:)",
            main_actor,
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn system_action_prefers_in_app(
        main: MainThread,
        since: Since26_0,
        url: Option<&Url>,
        prefers_in_app: bool,
    ) -> OpenUrlActionResult {
        let _ = (since, url, prefers_in_app);
        main.never()
    }
}

/// `SwiftUI.OpenWindowAction`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.OpenWindowAction"))]
pub struct OpenWindowAction {
    pub(crate) absent: Absent,
}

impl Clone for OpenWindowAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl OpenWindowAction {
    /// `SwiftUI.OpenWindowAction.callAsFunction(id:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "callAsFunction(id:)", main_actor)
    )]
    pub fn call_as_function_id(&self, main: MainThread, id: &str) {
        let _ = id;
        main.never()
    }

    /// `SwiftUI.OpenWindowAction.callAsFunction(id:sharingBehavior:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "callAsFunction(id:sharingBehavior:)",
            throws,
            async,
            main_actor,
            available = "macOS 15.0"
        )
    )]
    pub fn call_as_function_id_sharing_behavior(
        &self,
        main: MainThread,
        id: &str,
        sharing_behavior: &OpenWindowActionSharingBehavior,
    ) -> Pending<Result<(), Error>> {
        let _ = (id, sharing_behavior);
        main.never()
    }
}

/// `SwiftUI.OpenWindowAction.SharingBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.OpenWindowAction.SharingBehavior",
        available = "macOS 15.0"
    )
)]
pub struct OpenWindowActionSharingBehavior {
    pub(crate) absent: Absent,
}

impl Clone for OpenWindowActionSharingBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
