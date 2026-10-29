// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DragGestureValue {
    /// `SwiftUI.DragGesture.Value.time`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "time"))]
    pub fn time(&self) -> Date {
        match self.absent {}
    }

    /// Sets `SwiftUI.DragGesture.Value.time`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "time", set))]
    pub fn set_time(&mut self, value: &Date) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.DragGesture.Value.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `SwiftUI.DragGesture.Value.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location", set))]
    pub fn set_location(&mut self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.DragGesture.Value.startLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startLocation"))]
    pub fn start_location(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `SwiftUI.DragGesture.Value.startLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startLocation", set))]
    pub fn set_start_location(&mut self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.DragGesture.Value.translation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "translation"))]
    pub fn translation(&self) -> CgSize {
        match self.absent {}
    }

    /// `SwiftUI.DragGesture.Value.velocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "velocity"))]
    pub fn velocity(&self) -> CgSize {
        match self.absent {}
    }

    /// `SwiftUI.DragGesture.Value.predictedEndLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "predictedEndLocation"))]
    pub fn predicted_end_location(&self) -> CgPoint {
        match self.absent {}
    }

    /// `SwiftUI.DragGesture.Value.predictedEndTranslation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "predictedEndTranslation"))]
    pub fn predicted_end_translation(&self) -> CgSize {
        match self.absent {}
    }
}

/// `SwiftUI.DropInfo`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DropInfo"))]
pub struct DropInfo {
    pub(crate) absent: Absent,
}

impl Clone for DropInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DropInfo {
    /// `SwiftUI.DropInfo.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> CgPoint {
        match self.absent {}
    }
}

/// `SwiftUI.DropProposal`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DropProposal"))]
pub struct DropProposal {
    pub(crate) absent: Absent,
}

impl Clone for DropProposal {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DropProposal {
    /// `SwiftUI.DropProposal.debugDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "debugDescription",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn debug_description(&self, since: Since26_0) -> String {
        let _ = since;
        match self.absent {}
    }
}

/// `SwiftUICore.DynamicTypeSize`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.DynamicTypeSize"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DynamicTypeSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "xSmall"))]
    XSmall,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "xLarge"))]
    XLarge,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "xxLarge"))]
    XxLarge,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "xxxLarge"))]
    XxxLarge,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "accessibility1"))]
    Accessibility1,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "accessibility2"))]
    Accessibility2,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "accessibility3"))]
    Accessibility3,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "accessibility4"))]
    Accessibility4,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "accessibility5"))]
    Accessibility5,
}

/// `SwiftUICore.Edge`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.Edge"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Edge {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
}

/// `SwiftUICore.EdgeInsets`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.EdgeInsets"))]
pub struct EdgeInsets {
    pub(crate) absent: Absent,
}

impl Clone for EdgeInsets {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
