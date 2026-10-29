// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `any UIKit.UINavigationItemRenameDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UINavigationItemRenameDelegate", main_actor)
)]
pub struct AnyUiNavigationItemRenameDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiNavigationItemRenameDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiNavigationItemRenameDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiNavigationItemRenameDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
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

impl UiNib {
    /// `UIKit.UINib.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        name: &str,
        bundle_or_nil: Option<&Bundle>,
    ) -> UiNib {
        let _ = (name, bundle_or_nil);
        main.never()
    }

    /// `UIKit.UINib.init(data:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:bundle:)"))]
    pub fn with_data_bundle(
        main: MainThread,
        data: &[u8],
        bundle_or_nil: Option<&Bundle>,
    ) -> UiNib {
        let _ = (data, bundle_or_nil);
        main.never()
    }

    /// `UIKit.UINib.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiNib {
        main.never()
    }
}

/// `UIKit.UINib.OptionsKey`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UINib.OptionsKey"))]
pub struct UiNibOptionsKey {
    pub(crate) absent: Absent,
}

impl Clone for UiNibOptionsKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiNibOptionsKey {
    /// `UIKit.UINib.OptionsKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> UiNibOptionsKey {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UINib.OptionsKey.externalObjects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "externalObjects", main_actor)
    )]
    pub fn external_objects(main: MainThread) -> UiNibOptionsKey {
        main.never()
    }
}
