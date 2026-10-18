#[derive(Debug, Clone, Default)]
pub struct CSSStyleDeclaration {
    pub css_text: String,
    pub length: i32,
}
impl CSSStyleDeclaration {
    pub fn get_property_value(&self, _property: &str) -> String {
        "".to_string()
    }
    pub fn set_property(&self, _property: &str, _value: &str, _priority: Option<&str>) {}
    pub fn remove_property(&self, _property: &str) -> String {
        "".to_string()
    }
}
