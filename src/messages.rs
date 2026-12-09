/*
 * Template Gettext Extractor
 * Copyright (C) 2026 - Present  Kevin Traini
 *
 * This program is free software; you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation; either version 2 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License along
 * with this program; if not, write to the Free Software Foundation, Inc.,
 * 51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA.
 */
use std::cmp::Ordering;

#[derive(Eq, PartialEq, Hash, Clone)]
pub enum Message {
    Gettext(String),
    NGettext(String, String),
    PGettext(String, String),
    NPGettext(String, String, String),
}

fn escape_string(string: &str) -> String {
    string.replace('"', "\\\"").replace("\n", "\\n")
}

impl Message {
    pub fn to_po_string(&self) -> String {
        match self {
            Message::Gettext(value) => format!("msgid \"{}\"\nmsgstr \"\"\n", escape_string(value)),
            Message::NGettext(singular, plural) => format!(
                "msgid \"{}\"\nmsgid_plural \"{}\"\nmsgstr[0] \"\"\nmsgstr[1] \"\"\n",
                escape_string(singular),
                escape_string(plural),
            ),
            Message::PGettext(context, value) => format!(
                "msgctxt \"{}\"\nmsgid \"{}\"\nmsgstr \"\"\n",
                escape_string(context),
                escape_string(value),
            ),
            Message::NPGettext(context, singular, plural) => format!(
                "msgctxt \"{}\"\nmsgid \"{}\"\nmsgid_plural \"{}\"\nmsgstr[0] \"\"\nmsgstr[1] \"\"\n",
                escape_string(context),
                escape_string(singular),
                escape_string(plural),
            ),
        }
    }

    fn to_comparable_string(&self) -> String {
        match self {
            Message::Gettext(value) => value.clone(),
            Message::NGettext(singular, plural) => format!("{singular}{plural}"),
            Message::PGettext(_, value) => value.clone(),
            Message::NPGettext(_, singular, plural) => format!("{singular}{plural}"),
        }
    }
}

impl PartialOrd for Message {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Message {
    fn cmp(&self, other: &Self) -> Ordering {
        self.to_comparable_string()
            .cmp(&other.to_comparable_string())
    }
}

#[cfg(test)]
mod tests {
    use crate::messages::Message;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_gettext() {
        assert_str_eq!(
            "msgid \"Hello\"\nmsgstr \"\"\n",
            Message::Gettext("Hello".to_string()).to_po_string()
        );
        assert_str_eq!(
            "msgid \"I'm John\"\nmsgstr \"\"\n",
            Message::Gettext("I'm John".to_string()).to_po_string()
        );
        assert_str_eq!(
            "msgid \"This \\\"text\\\"\"\nmsgstr \"\"\n",
            Message::Gettext("This \"text\"".to_string()).to_po_string()
        );
        assert_str_eq!(
            "msgid \"Some text with\\nline return\"\nmsgstr \"\"\n",
            Message::Gettext("Some text with\nline return".to_string()).to_po_string()
        );
    }

    #[test]
    fn text_ngettext() {
        assert_str_eq!(
            "msgid \"Singular\"\nmsgid_plural \"Plural\"\nmsgstr[0] \"\"\nmsgstr[1] \"\"\n",
            Message::NGettext("Singular".to_string(), "Plural".to_string()).to_po_string(),
        );
    }

    #[test]
    fn test_pgettext() {
        assert_str_eq!(
            "msgctxt \"Context\"\nmsgid \"Value\"\nmsgstr \"\"\n",
            Message::PGettext("Context".to_string(), "Value".to_string()).to_po_string(),
        )
    }

    #[test]
    fn text_npgettext() {
        assert_str_eq!(
            "msgctxt \"Context\"\nmsgid \"Singular\"\nmsgid_plural \"Plural\"\nmsgstr[0] \"\"\nmsgstr[1] \"\"\n",
            Message::NPGettext(
                "Context".to_string(),
                "Singular".to_string(),
                "Plural".to_string()
            )
            .to_po_string()
        )
    }
}
