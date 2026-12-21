use biome_rowan::TextRange;

use crate::{HtmlSyntaxKind, HtmlSyntaxToken, unquote};

#[derive(Debug, Clone, Eq, PartialEq)]
/// static values defined in JavaScript's expressions
pub enum StaticValue {
    Boolean(HtmlSyntaxToken),
    Null(HtmlSyntaxToken),
    Undefined(HtmlSyntaxToken),
    Number(HtmlSyntaxToken),
    BigInt(HtmlSyntaxToken),
    // The string can be empty.
    String(HtmlSyntaxToken),
    /// This is used to represent the empty template string.
    EmptyString(TextRange),
}

impl StaticValue {
    /// Return `true` if the value is falsy
    ///
    /// ## Examples
    ///
    /// ```
    /// use biome_html_syntax::{T, static_value::StaticValue};
    /// use biome_html_factory::make;
    ///
    /// let bool = make::token(T![false]);
    /// assert!(StaticValue::Boolean(bool).is_falsy());
    /// ```
    pub fn is_falsy(&self) -> bool {
        match self {
            Self::Boolean(token) => token.text_trimmed() == "false",
            Self::Null(_) | Self::Undefined(_) | Self::EmptyString(_) => true,
            Self::Number(token) => token.text_trimmed() == "0",
            Self::BigInt(token) => token.text_trimmed() == "0n",
            Self::String(_) => self.text().is_empty(),
        }
    }

    /// Return a string of the static value
    ///
    /// ## Examples
    ///
    /// ```
    /// use biome_html_syntax::{T, static_value::StaticValue};
    /// use biome_html_factory::make;
    ///
    /// let bool = make::token(T![false]);
    /// assert_eq!(StaticValue::Boolean(bool).text(), "false");
    /// ```
    pub fn text(&self) -> &str {
        match self {
            Self::Boolean(token)
            | Self::Null(token)
            | Self::Undefined(token)
            | Self::Number(token)
            | Self::BigInt(token) => token.text_trimmed(),
            Self::String(token) => {
                let text = token.text_trimmed();
                // Strip the delimiters of an HTML string literal. Unquoted
                // attribute values use the same token kind, so delimiters are
                // only stripped when the text starts and ends with the same
                // quote or backtick.
                let bytes = text.as_bytes();
                let is_delimited = bytes.len() >= 2
                    && matches!(bytes[0], b'"' | b'\'' | b'`')
                    && bytes[bytes.len() - 1] == bytes[0];
                let inner = if is_delimited
                    && matches!(token.kind(), HtmlSyntaxKind::HTML_STRING_LITERAL)
                {
                    // SAFETY: delimiter is a single ASCII character at both ends
                    &text[1..text.len() - 1]
                } else {
                    text
                };
                // Also strip JS string literal quotes (e.g. Vue binding :attr="'value'" yields inner = 'value')
                unquote(inner)
            }
            Self::EmptyString(_) => "",
        }
    }

    /// Return the range of the static value.
    ///
    /// ## Examples
    ///
    /// ```
    /// use biome_html_syntax::{T, static_value::StaticValue};
    /// use biome_html_factory::make;
    ///
    /// let bool = make::token(T![false]);
    /// assert_eq!(StaticValue::Boolean(bool.clone()).range(), bool.text_trimmed_range());
    /// ```
    pub fn range(&self) -> TextRange {
        match self {
            Self::Boolean(token)
            | Self::Null(token)
            | Self::Undefined(token)
            | Self::Number(token)
            | Self::BigInt(token)
            | Self::String(token) => token.text_trimmed_range(),
            Self::EmptyString(range) => *range,
        }
    }

    /// Return `true` if the static value doesn't match the given string value and it is
    /// 1. A string literal
    /// 2. A template literal with no substitutions
    ///
    /// ## Examples
    ///
    /// ```
    /// use biome_html_syntax::static_value::StaticValue;
    /// use biome_html_factory::make;
    ///
    /// let str_literal = make::html_string_literal("foo")
    ///     .with_leading_space();
    /// assert!(StaticValue::String(str_literal).is_not_string_constant("bar"));
    /// ```
    pub fn is_not_string_constant(&self, text: &str) -> bool {
        match self {
            Self::String(_) | Self::EmptyString(_) => self.text() != text,
            _ => false,
        }
    }

    /// Return a string if the static value is
    /// 1. A string literal
    /// 2. A template literal with no substitutions
    ///
    /// ## Examples
    ///
    /// ```
    /// use biome_html_syntax::static_value::StaticValue;
    /// use biome_html_factory::make;
    ///
    /// let str_literal = make::html_string_literal("foo")
    ///     .with_leading_space();
    /// assert_eq!(StaticValue::String(str_literal).as_string_constant().unwrap(), "foo");
    /// ```
    pub fn as_string_constant(&self) -> Option<&str> {
        match self {
            Self::String(_) | Self::EmptyString(_) => Some(self.text()),
            _ => None,
        }
    }
}

impl AsRef<str> for StaticValue {
    fn as_ref(&self) -> &str {
        self.text()
    }
}

#[cfg(test)]
mod tests {
    use biome_html_factory::syntax::HtmlElement;
    use biome_html_parser::{HtmlParserOptions, parse_html};
    use biome_rowan::AstNode;

    use super::StaticValue;
    use crate::{HtmlSyntaxKind, HtmlSyntaxToken};

    fn attribute_value(html: &str) -> String {
        let parsed = parse_html(html, HtmlParserOptions::default());
        let element = parsed
            .tree()
            .syntax()
            .descendants()
            .find_map(HtmlElement::cast)
            .unwrap();
        let attributes = element.opening_element().unwrap().attributes();
        let [attribute] = attributes.find_multiple_attributes_by_name(&["data-value"]);
        attribute
            .unwrap()
            .as_static_value()
            .unwrap()
            .text()
            .to_string()
    }

    #[test]
    fn text_strips_double_quotes() {
        assert_eq!(
            attribute_value(r#"<div data-value="module"></div>"#),
            "module"
        );
    }

    #[test]
    fn text_strips_single_quotes() {
        assert_eq!(attribute_value("<div data-value='module'></div>"), "module");
    }

    #[test]
    fn text_keeps_unquoted_value() {
        assert_eq!(attribute_value("<div data-value=module></div>"), "module");
    }

    #[test]
    fn text_keeps_short_unquoted_value() {
        assert_eq!(attribute_value("<div data-value=ts></div>"), "ts");
    }

    #[test]
    fn text_strips_backtick_delimiters() {
        let token =
            HtmlSyntaxToken::new_detached(HtmlSyntaxKind::HTML_STRING_LITERAL, "`module`", [], []);
        assert_eq!(StaticValue::String(token).text(), "module");
    }
}
