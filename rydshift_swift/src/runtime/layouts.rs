//! The runtime's declarations of layouts: a type's, a trait object's, and the tables generic code
//! reads them from (`slice/sort/Layout.swift`, `slice/sort/layout/`, `lang/DynamicLayout.swift`).

/// A declaration of the runtime's layouts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum LayoutName {
    TypeLayoutKind,
    RustLayout,
    DynamicLayout,
    LayoutNiche,
    LayoutRepr,
    LayoutInteger,
    TableItemsKind,
    ComposedIdentities,
    TabledLayouts,
    TabledLayout,
    LayoutFrames,
    UnreadLayout,
    LayoutError,
    UnsizedTail,
    MeasureStep,
}

impl LayoutName {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::TypeLayoutKind => "TypeLayoutKind",
            Self::RustLayout => "RustLayout",
            Self::DynamicLayout => "DynamicLayout",
            Self::LayoutNiche => "LayoutNiche",
            Self::LayoutRepr => "LayoutRepr",
            Self::LayoutInteger => "LayoutInteger",
            Self::TableItemsKind => "TableItemsKind",
            Self::ComposedIdentities => "ComposedIdentities",
            Self::TabledLayouts => "TabledLayouts",
            Self::TabledLayout => "TabledLayout",
            Self::LayoutFrames => "LayoutFrames",
            Self::UnreadLayout => "UnreadLayout",
            Self::LayoutError => "LayoutError",
            Self::UnsizedTail => "UnsizedTail",
            Self::MeasureStep => "MeasureStep",
        }
    }
}
