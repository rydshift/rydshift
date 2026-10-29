// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.OnInsertTableRowModifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.OnInsertTableRowModifier")
)]
pub struct OnInsertTableRowModifier {
    pub(crate) absent: Absent,
}

impl Clone for OnInsertTableRowModifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.OpacityTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.OpacityTransition")
)]
pub struct OpacityTransition {
    pub(crate) absent: Absent,
}

impl Clone for OpacityTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl OpacityTransition {
    /// `SwiftUICore.OpacityTransition.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> OpacityTransition {
        platform.never()
    }

    /// `SwiftUICore.OpacityTransition.properties`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "properties", main_actor)
    )]
    pub fn properties(main: MainThread) -> TransitionProperties {
        main.never()
    }
}

/// `SwiftUI.OpenDocumentAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.OpenDocumentAction", available = "macOS 15.0")
)]
pub struct OpenDocumentAction {
    pub(crate) absent: Absent,
}

impl Clone for OpenDocumentAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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

/// `SwiftUICore.OpenURLAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.OpenURLAction")
)]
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
    /// `SwiftUICore.OpenURLAction.init(handler:)`.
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

    /// `SwiftUICore.OpenURLAction.callAsFunction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "callAsFunction(_:)", main_actor)
    )]
    pub fn call_as_function(&self, main: MainThread, url: &Url) {
        let _ = url;
        main.never()
    }

    /// `SwiftUICore.OpenURLAction.callAsFunction(_:prefersInApp:)`.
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

    /// `SwiftUICore.OpenURLAction.callAsFunction(_:completion:)`.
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

/// `SwiftUICore.OpenURLAction.Result`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.OpenURLAction.Result")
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
    /// `SwiftUICore.OpenURLAction.Result.handled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "handled", main_actor)
    )]
    pub fn handled(main: MainThread) -> OpenUrlActionResult {
        main.never()
    }

    /// `SwiftUICore.OpenURLAction.Result.discarded`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "discarded", main_actor)
    )]
    pub fn discarded(main: MainThread) -> OpenUrlActionResult {
        main.never()
    }

    /// `SwiftUICore.OpenURLAction.Result.systemAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "systemAction", main_actor)
    )]
    pub fn system_action(main: MainThread) -> OpenUrlActionResult {
        main.never()
    }

    /// `SwiftUICore.OpenURLAction.Result.systemAction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "systemAction(_:)", main_actor)
    )]
    pub fn system_action_url(main: MainThread, url: &Url) -> OpenUrlActionResult {
        let _ = url;
        main.never()
    }

    /// `SwiftUICore.OpenURLAction.Result.systemAction(_:prefersInApp:)`.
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
