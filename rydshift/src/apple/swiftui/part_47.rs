// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FocusInteractions {
    /// `SwiftUI.FocusInteractions.activate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "activate"))]
    pub fn activate(platform: Platform) -> FocusInteractions {
        platform.never()
    }

    /// `SwiftUI.FocusInteractions.edit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "edit"))]
    pub fn edit(platform: Platform) -> FocusInteractions {
        platform.never()
    }

    /// `SwiftUI.FocusInteractions.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> FocusInteractions {
        platform.never()
    }

    /// `SwiftUI.FocusInteractions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUI.FocusInteractions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue", set))]
    pub fn set_raw_value(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.FocusInteractions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> FocusInteractions {
        let _ = raw_value;
        platform.never()
    }
}

/// `SwiftUI.FocusedBinding`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.FocusedBinding"))]
pub struct FocusedBinding<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for FocusedBinding<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

impl<Value> FocusedBinding<Value> {
    /// `SwiftUI.FocusedBinding.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue"))]
    pub fn wrapped_value(&self) -> Option<Value>
    where
        Value: Copy,
    {
        match self.absent {}
    }

    /// Sets `SwiftUI.FocusedBinding.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue", set))]
    pub fn set_wrapped_value(&self, value: Option<Value>)
    where
        Value: Copy,
    {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.FocusedValue`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.FocusedValue"))]
pub struct FocusedValue<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for FocusedValue<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

impl<Value> FocusedValue<Value> {
    /// `SwiftUI.FocusedValue.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue"))]
    pub fn wrapped_value(&self) -> Option<Value>
    where
        Value: Copy,
    {
        match self.absent {}
    }
}

/// `SwiftUI.FocusedValues`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.FocusedValues"))]
pub struct FocusedValues {
    pub(crate) absent: Absent,
}

impl Clone for FocusedValues {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.Font`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Font"))]
pub struct Font {
    pub(crate) absent: Absent,
}

impl Clone for Font {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Font {
    /// `SwiftUI.Font.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.Font.largeTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "largeTitle"))]
    pub fn large_title(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUI.Font.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title"))]
    pub fn title(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUI.Font.title2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title2"))]
    pub fn title2(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUI.Font.title3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title3"))]
    pub fn title3(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUI.Font.headline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "headline"))]
    pub fn headline(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUI.Font.subheadline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "subheadline"))]
    pub fn subheadline(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUI.Font.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "body"))]
    pub fn body(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUI.Font.callout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "callout"))]
    pub fn callout(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUI.Font.footnote`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "footnote"))]
    pub fn footnote(platform: Platform) -> Font {
        platform.never()
    }
}
