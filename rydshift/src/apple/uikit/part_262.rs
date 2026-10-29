// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiNavigationItem {
    /// `UIKit.UINavigationItem.standardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardAppearance"))]
    pub fn standard_appearance(&self) -> Option<UiNavigationBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.standardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardAppearance", set))]
    pub fn set_standard_appearance(&self, value: Option<&UiNavigationBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.compactAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compactAppearance"))]
    pub fn compact_appearance(&self) -> Option<UiNavigationBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.compactAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compactAppearance", set))]
    pub fn set_compact_appearance(&self, value: Option<&UiNavigationBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.scrollEdgeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollEdgeAppearance"))]
    pub fn scroll_edge_appearance(&self) -> Option<UiNavigationBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.scrollEdgeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollEdgeAppearance", set))]
    pub fn set_scroll_edge_appearance(&self, value: Option<&UiNavigationBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.compactScrollEdgeAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "compactScrollEdgeAppearance")
    )]
    pub fn compact_scroll_edge_appearance(&self) -> Option<UiNavigationBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.compactScrollEdgeAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "compactScrollEdgeAppearance", set)
    )]
    pub fn set_compact_scroll_edge_appearance(&self, value: Option<&UiNavigationBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiNavigationItem {
        main.never()
    }

    /// `UIKit.UINavigationItem.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `UIKit.UINavigationItem.BackButtonDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UINavigationItem.BackButtonDisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiNavigationItemBackButtonDisplayMode(pub isize);

impl UiNavigationItemBackButtonDisplayMode {
    /// `UIKit.UINavigationItem.BackButtonDisplayMode.default`.
    pub const DEFAULT: UiNavigationItemBackButtonDisplayMode =
        UiNavigationItemBackButtonDisplayMode(0);

    /// `UIKit.UINavigationItem.BackButtonDisplayMode.generic`.
    pub const GENERIC: UiNavigationItemBackButtonDisplayMode =
        UiNavigationItemBackButtonDisplayMode(1);

    /// `UIKit.UINavigationItem.BackButtonDisplayMode.minimal`.
    pub const MINIMAL: UiNavigationItemBackButtonDisplayMode =
        UiNavigationItemBackButtonDisplayMode(2);
}

/// `UIKit.UINavigationItem.ItemStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UINavigationItem.ItemStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiNavigationItemItemStyle(pub isize);

impl UiNavigationItemItemStyle {
    /// `UIKit.UINavigationItem.ItemStyle.navigator`.
    pub const NAVIGATOR: UiNavigationItemItemStyle = UiNavigationItemItemStyle(0);

    /// `UIKit.UINavigationItem.ItemStyle.browser`.
    pub const BROWSER: UiNavigationItemItemStyle = UiNavigationItemItemStyle(1);

    /// `UIKit.UINavigationItem.ItemStyle.editor`.
    pub const EDITOR: UiNavigationItemItemStyle = UiNavigationItemItemStyle(2);
}

/// `UIKit.UINavigationItem.LargeTitleDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UINavigationItem.LargeTitleDisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiNavigationItemLargeTitleDisplayMode(pub isize);

impl UiNavigationItemLargeTitleDisplayMode {
    /// `UIKit.UINavigationItem.LargeTitleDisplayMode.automatic`.
    pub const AUTOMATIC: UiNavigationItemLargeTitleDisplayMode =
        UiNavigationItemLargeTitleDisplayMode(0);

    /// `UIKit.UINavigationItem.LargeTitleDisplayMode.always`.
    pub const ALWAYS: UiNavigationItemLargeTitleDisplayMode =
        UiNavigationItemLargeTitleDisplayMode(1);

    /// `UIKit.UINavigationItem.LargeTitleDisplayMode.never`.
    pub const NEVER: UiNavigationItemLargeTitleDisplayMode =
        UiNavigationItemLargeTitleDisplayMode(2);

    /// `UIKit.UINavigationItem.LargeTitleDisplayMode.inline`.
    pub const INLINE: UiNavigationItemLargeTitleDisplayMode =
        UiNavigationItemLargeTitleDisplayMode(3);
}

/// `UIKit.UINavigationItem.SearchBarPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UINavigationItem.SearchBarPlacement")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiNavigationItemSearchBarPlacement(pub isize);

impl UiNavigationItemSearchBarPlacement {
    /// `UIKit.UINavigationItem.SearchBarPlacement.automatic`.
    pub const AUTOMATIC: UiNavigationItemSearchBarPlacement = UiNavigationItemSearchBarPlacement(0);

    /// `UIKit.UINavigationItem.SearchBarPlacement.integrated`.
    pub const INTEGRATED: UiNavigationItemSearchBarPlacement =
        UiNavigationItemSearchBarPlacement(1);

    /// `UIKit.UINavigationItem.SearchBarPlacement.stacked`.
    pub const STACKED: UiNavigationItemSearchBarPlacement = UiNavigationItemSearchBarPlacement(2);

    /// `UIKit.UINavigationItem.SearchBarPlacement.integratedCentered`.
    pub const INTEGRATED_CENTERED: UiNavigationItemSearchBarPlacement =
        UiNavigationItemSearchBarPlacement(3);

    /// `UIKit.UINavigationItem.SearchBarPlacement.integratedButton`.
    pub const INTEGRATED_BUTTON: UiNavigationItemSearchBarPlacement =
        UiNavigationItemSearchBarPlacement(4);
}

/// `UIKit.UINib`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UINib", main_actor))]
pub struct UiNib {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiNib {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiNib {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UINib`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiNib> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiNib) -> bool {
        let _ = other;
        match self.absent {}
    }
}
