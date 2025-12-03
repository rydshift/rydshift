// #### Routing side #########################################################
#[derive(Debug)]
pub struct Params {
    pub slug: String,
}

#[derive(Debug)]
pub struct LoadContext {
    pub params: Params,
    // later: pub url: String, pub fetch: JsFetch, …
}

// #### Response side ########################################################
#[derive(Debug)]
pub enum LoadResult<T> {
    Ok(T),
    Redirect(String), // location
    Error(u16),       // status
}

// #### Web API Shims ########################################################

pub mod web_api {
    pub type DOMString = String;
    pub type Any = String; // Placeholder for 'any'
    
    pub mod events {
        use super::dom::EventTarget;
        
        #[derive(Debug, Clone)]
        pub struct Event {
            pub type_: String,
            pub target: Option<EventTarget>,
            pub current_target: Option<EventTarget>,
            pub bubbles: bool,
            pub cancelable: bool,
            pub default_prevented: bool,
            pub is_trusted: bool,
            pub time_stamp: f64,
        }
        impl Event {
            pub fn new(type_: &str) -> Self {
                Self {
                    type_: type_.to_string(),
                    target: None,
                    current_target: None,
                    bubbles: false,
                    cancelable: false,
                    default_prevented: false,
                    is_trusted: false,
                    time_stamp: 0.0,
                }
            }
            pub fn prevent_default(&self) {}
            pub fn stop_propagation(&self) {}
            pub fn stop_immediate_propagation(&self) {}
        }

        #[derive(Debug, Clone)]
        pub struct UIEvent {
            pub event: Event,
            pub detail: i64,
            pub view: Option<super::window::Window>,
        }

        #[derive(Debug, Clone)]
        pub struct MouseEvent {
            pub ui_event: UIEvent,
            pub client_x: f64,
            pub client_y: f64,
            pub screen_x: f64,
            pub screen_y: f64,
            pub movement_x: f64,
            pub movement_y: f64,
            pub button: i16,
            pub buttons: u16,
            pub alt_key: bool,
            pub ctrl_key: bool,
            pub meta_key: bool,
            pub shift_key: bool,
        }

        #[derive(Debug, Clone)]
        pub struct KeyboardEvent {
            pub ui_event: UIEvent,
            pub key: String,
            pub code: String,
            pub location: u32,
            pub ctrl_key: bool,
            pub shift_key: bool,
            pub alt_key: bool,
            pub meta_key: bool,
            pub repeat: bool,
            pub is_composing: bool,
        }
        
        #[derive(Debug, Clone)]
        pub struct FocusEvent {
            pub ui_event: UIEvent,
            pub related_target: Option<EventTarget>,
        }

        #[derive(Debug, Clone)]
        pub struct WheelEvent {
            pub mouse_event: MouseEvent,
            pub delta_x: f64,
            pub delta_y: f64,
            pub delta_z: f64,
            pub delta_mode: u32,
        }

        // Specialized Events
        #[derive(Debug, Clone, Default)] pub struct BeforeUnloadEvent;
        #[derive(Debug, Clone, Default)] pub struct ErrorEvent;
        #[derive(Debug, Clone, Default)] pub struct HashChangeEvent;
        #[derive(Debug, Clone, Default)] pub struct MessageEvent;
        #[derive(Debug, Clone, Default)] pub struct PageTransitionEvent;
        #[derive(Debug, Clone, Default)] pub struct PromiseRejectionEvent;
    }

    pub mod dom {
        use super::events::Event;
        
        #[derive(Debug, Clone)]
        pub struct EventTarget;
        impl EventTarget {
            pub fn add_event_listener(&self, type_: &str, listener: fn(Event)) {}
            pub fn remove_event_listener(&self, type_: &str, listener: fn(Event)) {}
            pub fn dispatch_event(&self, event: Event) -> bool { true }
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
            pub fn append_child(&self, node: Node) -> Node { node }
            pub fn remove_child(&self, node: Node) -> Node { node }
            pub fn replace_child(&self, new_node: Node, old_node: Node) -> Node { old_node }
            pub fn clone_node(&self, deep: bool) -> Node { self.clone() }
            pub fn contains(&self, other: Option<Node>) -> bool { false }
        }

        #[derive(Debug, Clone)]
        pub struct DOMTokenList;
        impl DOMTokenList {
            pub fn add(&self, token: &str) {}
            pub fn remove(&self, token: &str) {}
            pub fn toggle(&self, token: &str, force: Option<bool>) -> bool { false }
            pub fn contains(&self, token: &str) -> bool { false }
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
            pub fn get_attribute(&self, name: &str) -> Option<String> { None }
            pub fn set_attribute(&self, name: &str, value: &str) {}
            pub fn remove_attribute(&self, name: &str) {}
            pub fn has_attribute(&self, name: &str) -> bool { false }
            pub fn get_elements_by_tag_name(&self, name: &str) -> Vec<Element> { vec![] }
            pub fn get_elements_by_class_name(&self, name: &str) -> Vec<Element> { vec![] }
            pub fn query_selector(&self, selectors: &str) -> Option<Element> { None }
            pub fn query_selector_all(&self, selectors: &str) -> Vec<Element> { vec![] }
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
            pub fn get_element_by_id(&self, id: &str) -> Option<Element> { None }
            pub fn get_elements_by_tag_name(&self, name: &str) -> Vec<Element> { vec![] }
            pub fn get_elements_by_class_name(&self, name: &str) -> Vec<Element> { vec![] }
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
            pub fn query_selector(&self, selectors: &str) -> Option<Element> { None }
            pub fn query_selector_all(&self, selectors: &str) -> Vec<Element> { vec![] }
        }
    }

    pub mod html {
        use super::dom::Element;

        #[derive(Debug, Clone)]
        pub struct HTMLElement {
            pub element: Element,
            pub title: String,
            pub lang: String,
            pub dir: String,
            pub hidden: bool,
            pub inner_text: String,
        }
        impl HTMLElement {
             pub fn click(&self) {}
             pub fn focus(&self) {}
             pub fn blur(&self) {}
        }

        // Basic macro for defining HTML elements that wrap HTMLElement
        macro_rules! define_html_element {
            ($name:ident) => {
                #[derive(Debug, Clone)]
                pub struct $name {
                    pub html_element: HTMLElement,
                }
            }
        }

        define_html_element!(HTMLAnchorElement);
        define_html_element!(HTMLAreaElement);
        define_html_element!(HTMLAudioElement);
        define_html_element!(HTMLBaseElement);
        define_html_element!(HTMLBodyElement);
        define_html_element!(HTMLBRElement);
        define_html_element!(HTMLButtonElement);
        define_html_element!(HTMLCanvasElement);
        define_html_element!(HTMLDataElement);
        define_html_element!(HTMLDataListElement);
        define_html_element!(HTMLDialogElement);
        define_html_element!(HTMLDivElement);
        define_html_element!(HTMLDListElement);
        define_html_element!(HTMLElementStub); // Avoid conflict with base HTMLElement if needed
        define_html_element!(HTMLEmbedElement);
        define_html_element!(HTMLFieldSetElement);
        define_html_element!(HTMLFormElement);
        define_html_element!(HTMLHeadElement);
        define_html_element!(HTMLHeadingElement);
        define_html_element!(HTMLHRElement);
        define_html_element!(HTMLHtmlElement);
        define_html_element!(HTMLIFrameElement);
        define_html_element!(HTMLImageElement);
        define_html_element!(HTMLInputElement);
        define_html_element!(HTMLLabelElement);
        define_html_element!(HTMLLegendElement);
        define_html_element!(HTMLLIElement);
        define_html_element!(HTMLLinkElement);
        define_html_element!(HTMLMapElement);
        define_html_element!(HTMLMediaElement);
        define_html_element!(HTMLMenuElement);
        define_html_element!(HTMLMetaElement);
        define_html_element!(HTMLMeterElement);
        define_html_element!(HTMLModElement);
        define_html_element!(HTMLObjectElement);
        define_html_element!(HTMLOListElement);
        define_html_element!(HTMLOptGroupElement);
        define_html_element!(HTMLOptionElement);
        define_html_element!(HTMLOutputElement);
        define_html_element!(HTMLParagraphElement);
        define_html_element!(HTMLPictureElement);
        define_html_element!(HTMLPreElement);
        define_html_element!(HTMLProgressElement);
        define_html_element!(HTMLQuoteElement);
        define_html_element!(HTMLScriptElement);
        define_html_element!(HTMLSelectElement);
        define_html_element!(HTMLSourceElement);
        define_html_element!(HTMLSpanElement);
        define_html_element!(HTMLStyleElement);
        define_html_element!(HTMLTableCaptionElement);
        define_html_element!(HTMLTableCellElement);
        define_html_element!(HTMLTableColElement);
        define_html_element!(HTMLTableElement);
        define_html_element!(HTMLTableRowElement);
        define_html_element!(HTMLTableSectionElement);
        define_html_element!(HTMLTextAreaElement);
        define_html_element!(HTMLTemplateElement);
        define_html_element!(HTMLTimeElement);
        define_html_element!(HTMLTitleElement);
        define_html_element!(HTMLTrackElement);
        define_html_element!(HTMLUListElement);
        define_html_element!(HTMLUnknownElement);
        define_html_element!(HTMLVideoElement);

        // Collections/Other
        #[derive(Debug, Clone, Default)] pub struct HTMLFormControlsCollection;
        #[derive(Debug, Clone, Default)] pub struct HTMLOptionsCollection;
        #[derive(Debug, Clone, Default)] pub struct DOMStringMap;
        #[derive(Debug, Clone, Default)] pub struct ImageData;
        #[derive(Debug, Clone, Default)] pub struct TimeRanges;
        #[derive(Debug, Clone, Default)] pub struct ValidityState;
        #[derive(Debug, Clone, Default)] pub struct RadioNodeList;
    }

    pub mod window {
        use super::dom::{Document, Element, EventTarget};
        use super::events::Event;

        #[derive(Debug, Clone)]
        pub struct Window {
            pub event_target: EventTarget,
            pub document: Document,
            pub inner_width: f64,
            pub inner_height: f64,
            pub location: Location,
            pub navigator: Navigator,
            pub local_storage: Storage,
            pub session_storage: Storage,
            pub history: History,
        }
        impl Window {
             pub fn alert(&self, msg: &str) { println!("Alert: {}", msg); }
             pub fn confirm(&self, msg: &str) -> bool { println!("Confirm: {}", msg); false }
             pub fn prompt(&self, msg: &str, default: Option<&str>) -> Option<String> { 
                 println!("Prompt: {} ({:?})", msg, default); None 
             }
             pub fn set_timeout(&self, handler: fn(), timeout: i32) -> i32 { 1 }
             pub fn clear_timeout(&self, id: i32) {}
             pub fn set_interval(&self, handler: fn(), timeout: i32) -> i32 { 1 }
             pub fn clear_interval(&self, id: i32) {}
             pub fn request_animation_frame(&self, callback: fn(f64)) -> i32 { 1 }
             pub fn cancel_animation_frame(&self, id: i32) {}
             pub fn fetch(&self, url: &str) {} // Simplified
        }

        #[derive(Debug, Clone, Default)]
        pub struct Location {
            pub href: String,
            pub protocol: String,
            pub host: String,
            pub hostname: String,
            pub port: String,
            pub pathname: String,
            pub search: String,
            pub hash: String,
            pub origin: String,
        }
        impl Location {
            pub fn assign(&self, url: &str) {}
            pub fn replace(&self, url: &str) {}
            pub fn reload(&self) {}
        }

        #[derive(Debug, Clone, Default)]
        pub struct Navigator {
            pub user_agent: String,
            pub language: String,
            pub on_line: bool,
        }

        #[derive(Debug, Clone, Default)]
        pub struct History {
            pub length: i32,
        }
        impl History {
            pub fn back(&self) {}
            pub fn forward(&self) {}
            pub fn go(&self, delta: i32) {}
            pub fn push_state(&self, data: &str, title: &str, url: Option<&str>) {}
            pub fn replace_state(&self, data: &str, title: &str, url: Option<&str>) {}
        }
        
        #[derive(Debug, Clone, Default)]
        pub struct Storage;
        impl Storage {
            pub fn length(&self) -> i32 { 0 }
            pub fn key(&self, index: i32) -> Option<String> { None }
            pub fn get_item(&self, key: &str) -> Option<String> { None }
            pub fn set_item(&self, key: &str, value: &str) {}
            pub fn remove_item(&self, key: &str) {}
            pub fn clear(&self) {}
        }
    }

    pub mod css {
        #[derive(Debug, Clone, Default)]
        pub struct CSSStyleDeclaration {
             pub css_text: String,
             pub length: i32,
        }
        impl CSSStyleDeclaration {
            pub fn get_property_value(&self, property: &str) -> String { "".to_string() }
            pub fn set_property(&self, property: &str, value: &str, priority: Option<&str>) {}
            pub fn remove_property(&self, property: &str) -> String { "".to_string() }
        }
    }
    
    // Other globals
    #[derive(Debug, Clone, Default)] pub struct MessageChannel;
    #[derive(Debug, Clone, Default)] pub struct MessagePort;
    #[derive(Debug, Clone, Default)] pub struct WorkletGlobalScope;
    #[derive(Debug, Clone, Default)] pub struct UserActivation;
    #[derive(Debug, Clone, Default)] pub struct PageRevealEvent;
    #[derive(Debug, Clone, Default)] pub struct PageSwapEvent;
    #[derive(Debug, Clone, Default)] pub struct Plugin;
    #[derive(Debug, Clone, Default)] pub struct PluginArray;

    pub mod console {
        pub fn log(msg: &str) { println!("{}", msg); }
        pub fn error(msg: &str) { eprintln!("{}", msg); }
        pub fn warn(msg: &str) { println!("WARN: {}", msg); }
        pub fn info(msg: &str) { println!("INFO: {}", msg); }
    }
    
    pub struct JsDate;
    impl JsDate {
        pub fn now() -> f64 { 0.0 }
    }
    
    pub struct JsMath;
    impl JsMath {
        pub fn random() -> f64 { 0.0 }
    }
    
    pub struct JsJSON;
    impl JsJSON {
        pub fn parse(s: &str) -> Option<String> { Some(s.to_string()) }
        pub fn stringify(v: &str) -> String { v.to_string() }
    }
}