//! Template literals.

use oxc_ast::ast::{Expression, TemplateElement, TemplateElementValue};
use oxc_span::SPAN;

use super::Js;

/// `text` as a template literal's source writes it: a backslash, a backtick and a `$` are
/// escaped, and a carriage return too, which a template would otherwise read as a newline.
fn raw(text: &str) -> String {
    let mut written = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '\\' => written.push_str("\\\\"),
            '`' => written.push_str("\\`"),
            '$' => written.push_str("\\$"),
            '\r' => written.push_str("\\r"),
            other => written.push(other),
        }
    }
    written
}

impl<'a> Js<'a> {
    /// A template literal of `texts` around `values`, one more text than there are values.
    pub fn template(&self, texts: &[String], values: Vec<Expression<'a>>) -> Expression<'a> {
        let last = texts.len().saturating_sub(1);
        let elements = texts.iter().enumerate().map(|(position, text)| {
            TemplateElement::new(
                SPAN,
                TemplateElementValue {
                    raw: self.str(&raw(text)),
                    cooked: Some(self.str(text).into()),
                },
                position == last,
                self,
            )
        });
        Expression::new_template_literal(SPAN, self.vec(elements), self.vec(values), self)
    }
}

#[cfg(test)]
mod tests {
    use super::raw;

    #[test]
    fn what_a_template_reads_as_its_own_is_escaped() {
        assert_eq!(raw("a `b` ${c} \\ d\r\n"), "a \\`b\\` \\${c} \\\\ d\\r\n");
        assert_eq!(raw("plain"), "plain");
    }
}
