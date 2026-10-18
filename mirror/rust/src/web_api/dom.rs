use super::events::Event;

#[derive(Debug, Clone)]
pub struct EventTarget;
impl EventTarget {
    pub fn add_event_listener(&self, _type_: &str, _listener: fn(Event)) {}
    pub fn remove_event_listener(&self, _type_: &str, _listener: fn(Event)) {}
    pub fn dispatch_event(&self, _event: Event) -> bool {
        true
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    pub event_target: EventTarget,
    pub node_name: String,
    pub node_type: u16,
    pub node_value: Option<String>,
    pub parent_node: Option<Box<Node>>,
    pub child_nodes: Vec<Node>,
    pub first_child: Option<Box<Node>>,
    pub last_child: Option<Box<Node>>,
    pub previous_sibling: Option<Box<Node>>,
    pub next_sibling: Option<Box<Node>>,
    pub text_content: Option<String>,
}
impl Node {
    pub fn append_child(&self, node: Node) -> Node {
        node
    }
    pub fn remove_child(&self, node: Node) -> Node {
        node
    }
    pub fn replace_child(&self, _new_node: Node, old_node: Node) -> Node {
        old_node
    }
    pub fn clone_node(&self, _deep: bool) -> Node {
        self.clone()
    }
    pub fn contains(&self, _other: Option<Node>) -> bool {
        false
    }
}

#[derive(Debug, Clone)]
pub struct DOMTokenList;
impl DOMTokenList {
    pub fn add(&self, _token: &str) {}
    pub fn remove(&self, _token: &str) {}
    pub fn toggle(&self, _token: &str, _force: Option<bool>) -> bool {
        false
    }
    pub fn contains(&self, _token: &str) -> bool {
        false
    }
}

#[derive(Debug, Clone)]
pub struct Element {
    pub node: Node,
    pub id: String,
    pub class_name: String,
    pub class_list: DOMTokenList,
    pub tag_name: String,
    pub inner_html: String,
    pub outer_html: String,
}
impl Element {
    pub fn get_attribute(&self, _name: &str) -> Option<String> {
        None
    }
    pub fn set_attribute(&self, _name: &str, _value: &str) {}
    pub fn remove_attribute(&self, _name: &str) {}
    pub fn has_attribute(&self, _name: &str) -> bool {
        false
    }
    pub fn get_elements_by_tag_name(&self, _name: &str) -> Vec<Element> {
        vec![]
    }
    pub fn get_elements_by_class_name(&self, _name: &str) -> Vec<Element> {
        vec![]
    }
    pub fn query_selector(&self, _selectors: &str) -> Option<Element> {
        None
    }
    pub fn query_selector_all(&self, _selectors: &str) -> Vec<Element> {
        vec![]
    }
    pub fn remove(&self) {}
}

#[derive(Debug, Clone)]
pub struct Document {
    pub node: Node,
    pub body: Option<super::html::HTMLElement>,
    pub head: Option<super::html::HTMLHeadElement>,
    pub title: String,
    pub url: String,
    pub cookie: String,
}
impl Document {
    pub fn get_element_by_id(&self, _id: &str) -> Option<Element> {
        None
    }
    pub fn get_elements_by_tag_name(&self, _name: &str) -> Vec<Element> {
        vec![]
    }
    pub fn get_elements_by_class_name(&self, _name: &str) -> Vec<Element> {
        vec![]
    }
    pub fn create_element(&self, tag_name: &str) -> Element {
        Element {
            node: Node {
                event_target: EventTarget,
                node_name: tag_name.to_uppercase(),
                node_type: 1,
                node_value: None,
                parent_node: None,
                child_nodes: vec![],
                first_child: None,
                last_child: None,
                previous_sibling: None,
                next_sibling: None,
                text_content: None,
            },
            id: "".to_string(),
            class_name: "".to_string(),
            class_list: DOMTokenList,
            tag_name: tag_name.to_uppercase(),
            inner_html: "".to_string(),
            outer_html: "".to_string(),
        }
    }
    pub fn create_text_node(&self, data: &str) -> Node {
        Node {
            event_target: EventTarget,
            node_name: "#text".to_string(),
            node_type: 3,
            node_value: Some(data.to_string()),
            parent_node: None,
            child_nodes: vec![],
            first_child: None,
            last_child: None,
            previous_sibling: None,
            next_sibling: None,
            text_content: Some(data.to_string()),
        }
    }
    pub fn query_selector(&self, _selectors: &str) -> Option<Element> {
        None
    }
    pub fn query_selector_all(&self, _selectors: &str) -> Vec<Element> {
        vec![]
    }
}
