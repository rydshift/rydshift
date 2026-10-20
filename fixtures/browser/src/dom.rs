//! Building and changing a document: elements, attributes, classes, styles, queries.

use rydshift_browser::sys::{
    Document, DocumentCreateElementError, Element, HtmlInputElement, NodeOrString, SyntaxError,
};
use rydshift_browser::{Error, Interface};

/// A list item with a class and a style, made and appended to `list`.
pub fn append_item(document: &Document, list: &Element, text: &str) -> Result<Element, Error> {
    let item = document.create_element("li")?;
    item.set_text_content(Some(text));
    item.set_attribute("data-kind", "item".into())?;
    item.class_list().add(&["entry", "fresh"])?;
    if let Ok(styled) = item
        .clone()
        .dyn_into::<rydshift_browser::sys::HtmlElement>()
    {
        styled.style().set_property("color", "rebeccapurple")?;
    }
    list.append_child(&item)?;
    Ok(item)
}

/// The texts of every element `selectors` selects.
pub fn texts(document: &Document, selectors: &str) -> Result<Vec<String>, Error> {
    let found = document.query_selector_all(selectors)?;
    Ok(found
        .values()
        .iter()
        .map(|node| node.text_content().unwrap_or_default())
        .collect())
}

/// The nearest ancestor `selectors` selects, or why the selector is not one.
pub fn nearest(element: &Element, selectors: &str) -> Result<Option<Element>, SyntaxError> {
    element.closest(selectors)
}

/// Replaces what `element` holds with a text and an element.
pub fn replace(document: &Document, element: &Element) -> Result<(), Error> {
    let strong = document.create_element("strong")?;
    strong.set_text_content(Some("now"));
    element.replace_children(&[
        NodeOrString::String("Updated ".to_string()),
        NodeOrString::Node((*strong).clone()),
    ])?;
    Ok(())
}

/// What the element named `name` is made of, told apart by what was wrong with the name.
pub fn made(document: &Document, name: &str) -> String {
    match document.create_element(name) {
        Ok(element) => element.tag_name(),
        Err(DocumentCreateElementError::InvalidCharacter(exception)) => exception.message(),
        Err(DocumentCreateElementError::NotSupported(exception)) => exception.name(),
    }
}

/// An input's value, checked or not.
pub fn field(document: &Document, id: &str) -> Option<(String, bool)> {
    let input = document
        .get_element_by_id(id)?
        .dyn_into::<HtmlInputElement>()
        .ok()?;
    Some((input.value(), input.checked()))
}
