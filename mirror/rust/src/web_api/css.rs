#![allow(warnings)]

#[derive(Debug, Clone, Default)]
pub struct CSSStyleDeclaration {
    pub css_text: String,
    pub length: i32,
}
impl CSSStyleDeclaration {
    pub fn get_property_value(&self, property: &str) -> String {
        "".to_string()
    }
    pub fn set_property(&self, property: &str, value: &str, priority: Option<&str>) {}
    pub fn remove_property(&self, property: &str) -> String {
        "".to_string()
    }
}
