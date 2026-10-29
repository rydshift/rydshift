// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl<Actions: View, Message: View> AlertScene<Actions, Message> {
    /// `SwiftUI.AlertScene.init(_:isPresented:actions:message:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(_:isPresented:actions:message:)",
            available = "macOS 15.0",
            builder = "actions",
            builder = "message"
        )
    )]
    pub fn with_is_presented_actions_message_localized_string_key(
        platform: Platform,
        title_key: &LocalizedStringKey,
        is_presented: &Binding<bool>,
        actions: Actions,
        message: Message,
    ) -> AlertScene<Actions, Message> {
        let _ = (title_key, is_presented, actions, message);
        platform.never()
    }

    /// `SwiftUI.AlertScene.init(_:isPresented:actions:message:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(_:isPresented:actions:message:)",
            available = "macOS 15.0",
            builder = "actions",
            builder = "message"
        )
    )]
    pub fn with_is_presented_actions_message_localized_string_resource(
        platform: Platform,
        title_resource: &LocalizedStringResource,
        is_presented: &Binding<bool>,
        actions: Actions,
        message: Message,
    ) -> AlertScene<Actions, Message> {
        let _ = (title_resource, is_presented, actions, message);
        platform.never()
    }

    /// `SwiftUI.AlertScene.init(_:isPresented:actions:message:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(_:isPresented:actions:message:)",
            available = "macOS 15.0",
            builder = "actions",
            builder = "message"
        )
    )]
    pub fn with_is_presented_actions_message_text(
        platform: Platform,
        title: &Text,
        is_presented: &Binding<bool>,
        actions: Actions,
        message: Message,
    ) -> AlertScene<Actions, Message> {
        let _ = (title, is_presented, actions, message);
        platform.never()
    }
}

/// `SwiftUI.Alignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Alignment"))]
pub struct Alignment {
    pub(crate) absent: Absent,
}

impl Clone for Alignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Alignment {
    /// `SwiftUI.Alignment.horizontal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontal"))]
    pub fn horizontal(&self) -> HorizontalAlignment {
        match self.absent {}
    }

    /// Sets `SwiftUI.Alignment.horizontal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontal", set))]
    pub fn set_horizontal(&mut self, value: &HorizontalAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Alignment.vertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "vertical"))]
    pub fn vertical(&self) -> VerticalAlignment {
        match self.absent {}
    }

    /// Sets `SwiftUI.Alignment.vertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "vertical", set))]
    pub fn set_vertical(&mut self, value: &VerticalAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Alignment.init(horizontal:vertical:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(horizontal:vertical:)"))]
    pub fn with_horizontal_vertical(
        platform: Platform,
        horizontal: &HorizontalAlignment,
        vertical: &VerticalAlignment,
    ) -> Alignment {
        let _ = (horizontal, vertical);
        platform.never()
    }

    /// `SwiftUI.Alignment.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "center"))]
    pub fn center(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top"))]
    pub fn top(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom"))]
    pub fn bottom(platform: Platform) -> Alignment {
        platform.never()
    }
}

impl Alignment {
    /// `SwiftUI.Alignment.topLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topLeading"))]
    pub fn top_leading(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.topTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topTrailing"))]
    pub fn top_trailing(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.bottomLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottomLeading"))]
    pub fn bottom_leading(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.bottomTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottomTrailing"))]
    pub fn bottom_trailing(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.centerFirstTextBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "centerFirstTextBaseline")
    )]
    pub fn center_first_text_baseline(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.centerLastTextBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "centerLastTextBaseline")
    )]
    pub fn center_last_text_baseline(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.leadingFirstTextBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "leadingFirstTextBaseline")
    )]
    pub fn leading_first_text_baseline(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.leadingLastTextBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "leadingLastTextBaseline")
    )]
    pub fn leading_last_text_baseline(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.trailingFirstTextBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "trailingFirstTextBaseline")
    )]
    pub fn trailing_first_text_baseline(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUI.Alignment.trailingLastTextBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "trailingLastTextBaseline")
    )]
    pub fn trailing_last_text_baseline(platform: Platform) -> Alignment {
        platform.never()
    }
}

/// `SwiftUI.AlternatingRowBackgroundBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.AlternatingRowBackgroundBehavior",
        available = "macOS 15.0"
    )
)]
pub struct AlternatingRowBackgroundBehavior {
    pub(crate) absent: Absent,
}

impl Clone for AlternatingRowBackgroundBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
