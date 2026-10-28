// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.shadowRoot`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowRoot"))]
    pub fn shadow_root(&self) -> Option<ShadowRoot> {
        match self.absent {}
    }

    /// `Element.customElementRegistry`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Element.customElementRegistry`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "customElementRegistry"))]
    pub fn custom_element_registry(
        &self,
        feature: crate::web::sys::features::ElementCustomElementRegistry,
    ) -> Option<CustomElementRegistry> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.closest`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "closest", throws))]
    pub fn closest(&self, selectors: &str) -> Result<Option<Element>, SyntaxError> {
        let _ = selectors;
        match self.absent {}
    }

    /// `Element.matches`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "matches", throws))]
    pub fn matches(&self, selectors: &str) -> Result<bool, SyntaxError> {
        let _ = selectors;
        match self.absent {}
    }

    /// `Element.getElementsByTagName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getElementsByTagName"))]
    pub fn get_elements_by_tag_name(&self, qualified_name: &str) -> HtmlCollection {
        let _ = qualified_name;
        match self.absent {}
    }

    /// `Element.getElementsByTagNameNS`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getElementsByTagNameNS", throws)
    )]
    pub fn get_elements_by_tag_name_ns(
        &self,
        namespace: Option<&str>,
        local_name: &str,
    ) -> Result<HtmlCollection, JsError> {
        let _ = (namespace, local_name);
        match self.absent {}
    }

    /// `Element.getElementsByClassName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getElementsByClassName"))]
    pub fn get_elements_by_class_name(&self, class_names: &str) -> HtmlCollection {
        let _ = class_names;
        match self.absent {}
    }

    /// `Element.insertAdjacentElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertAdjacentElement", throws))]
    pub fn insert_adjacent_element(
        &self,
        where_: &str,
        element: &Element,
    ) -> Result<Option<Element>, JsError> {
        let _ = (where_, element);
        match self.absent {}
    }

    /// `Element.insertAdjacentText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertAdjacentText", throws))]
    pub fn insert_adjacent_text(
        &self,
        where_: &str,
        data: &str,
    ) -> Result<(), ElementInsertAdjacentTextError> {
        let _ = (where_, data);
        match self.absent {}
    }

    /// `Element.children`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "children"))]
    pub fn children(&self) -> HtmlCollection {
        match self.absent {}
    }
}

impl Element {
    /// `Element.firstElementChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "firstElementChild"))]
    pub fn first_element_child(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `Element.lastElementChild`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lastElementChild"))]
    pub fn last_element_child(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `Element.childElementCount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "childElementCount"))]
    pub fn child_element_count(&self) -> u32 {
        match self.absent {}
    }

    /// `Element.prepend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "prepend", throws, variadic))]
    pub fn prepend(&self, nodes: &[NodeOrString]) -> Result<(), ElementPrependError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `Element.append`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "append", throws, variadic))]
    pub fn append(&self, nodes: &[NodeOrString]) -> Result<(), ElementAppendError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `Element.replaceChildren`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "replaceChildren", throws, variadic)
    )]
    pub fn replace_children(
        &self,
        nodes: &[NodeOrString],
    ) -> Result<(), ElementReplaceChildrenError> {
        let _ = nodes;
        match self.absent {}
    }

    /// `Element.moveBefore`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.moveBefore`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "moveBefore", throws))]
    pub fn move_before(
        &self,
        feature: crate::web::sys::features::ElementMoveBefore,
        node: &Node,
        child: Option<&Node>,
    ) -> Result<(), ElementMoveBeforeError> {
        let _ = (feature, node, child);
        match self.absent {}
    }

    /// `Element.querySelector`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "querySelector", throws))]
    pub fn query_selector(&self, selectors: &str) -> Result<Option<Element>, JsError> {
        let _ = selectors;
        match self.absent {}
    }

    /// `Element.querySelectorAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "querySelectorAll", throws))]
    pub fn query_selector_all(&self, selectors: &str) -> Result<NodeList, JsError> {
        let _ = selectors;
        match self.absent {}
    }

    /// `Element.previousElementSibling`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "previousElementSibling"))]
    pub fn previous_element_sibling(&self) -> Option<Element> {
        match self.absent {}
    }
}
