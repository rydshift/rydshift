// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CharacterData {
    /// `CharacterData.before`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "before", throws, variadic))]
    pub fn before(&self, nodes: &[NodeOrString]) -> Result<(), CharacterDataBeforeError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `CharacterData.after`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "after", throws, variadic))]
    pub fn after(&self, nodes: &[NodeOrString]) -> Result<(), CharacterDataAfterError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `CharacterData.replaceWith`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replaceWith", throws, variadic))]
    pub fn replace_with(
        &self,
        nodes: &[NodeOrString],
    ) -> Result<(), CharacterDataReplaceWithError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `CharacterData.remove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "remove"))]
    pub fn remove(&self) {
        match self.absent {}
    }
}

/// `Text`: [MDN](https://developer.mozilla.org/docs/Web/API/Text).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Text"))]
pub struct Text {
    pub(in crate::web::sys) parent: CharacterData,
}

impl std::ops::Deref for Text {
    type Target = CharacterData;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CharacterData {
        &self.parent
    }
}

impl Clone for Text {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Text {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Text {}

impl Handle for Text {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Text {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Text"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Text {
    /// `new Text(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Text", throws))]
    pub fn new(scope: &Window) -> Result<Text, JsError> {
        match scope.absent {}
    }

    /// `new Text(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Text", throws))]
    pub fn new_with_data(scope: &Window, data: &str) -> Result<Text, JsError> {
        let _ = data;
        match scope.absent {}
    }

    /// `Text.splitText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "splitText", throws))]
    pub fn split_text(&self, offset: u32) -> Result<Text, JsError> {
        let _ = offset;
        match self.absent {}
    }

    /// `Text.wholeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "wholeText", throws))]
    pub fn whole_text(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `Text.assignedSlot`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "assignedSlot"))]
    pub fn assigned_slot(&self) -> Option<HtmlSlotElement> {
        match self.absent {}
    }
}

/// `CDATASection`: [MDN](https://developer.mozilla.org/docs/Web/API/CDATASection).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CDATASection"))]
pub struct CdataSection {
    pub(in crate::web::sys) parent: Text,
}

impl std::ops::Deref for CdataSection {
    type Target = Text;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Text {
        &self.parent
    }
}

impl Clone for CdataSection {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CdataSection {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CdataSection {}

impl Handle for CdataSection {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CdataSection {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CDATASection"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
