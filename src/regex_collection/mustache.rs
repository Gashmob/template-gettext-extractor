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

use crate::regex_collection::RegexCollection;
use regex::Regex;

impl RegexCollection {
    pub fn mustache_collection() -> anyhow::Result<Self> {
        Ok(Self {
            gettext: Regex::new(r"\{\{# *gettext *}}(?<value>\s*\S.*?\s*)\{\{/ *gettext *}}")?,
            ngettext: Regex::new(
                r"\{\{# *ngettext *}}(?<singular>\s*\S.*?\s*)\|(?<plural>\s*\S.*?\s*)\|(?<n>\s*\S.*?\s*)\{\{/ *ngettext *}}",
            )?,
            pgettext: Regex::new(
                r"\{\{# *pgettext *}}(?<context>\s*\S.*?\s*)\|(?<value>\s*\S.*?\s*)\{\{/ *pgettext *}}",
            )?,
            npgettext: Regex::new(
                r"\{\{# *npgettext *}}(?<context>\s*\S.*?\s*)\|(?<singular>\s*\S.*?\s*)\|(?<plural>\s*\S.*?\s*)\|(?<n>\s*\S.*?\s*)\{\{/ *npgettext *}}",
            )?,
            dgettext: Regex::new(
                r"\{\{# *dgettext *}}(?<domain>\s*\S.*?\s*)\|(?<value>\s*\S.*?\s*)\{\{/ *dgettext *}}",
            )?,
            dngettext: Regex::new(
                r"\{\{# *dngettext *}}(?<domain>\s*\S.*?\s*)\|(?<singular>\s*\S.*?\s*)\|(?<plural>\s*\S.*?\s*)\|(?<n>\s*\S.*?\s*)\{\{/ *dngettext *}}",
            )?,
            dpgettext: Regex::new(
                r"\{\{# *dpgettext *}}(?<domain>\s*\S.*?\s*)\|(?<context>\s*\S.*?\s*)\|(?<value>\s*\S.*?\s*)\{\{/ *dpgettext *}}",
            )?,
            dnpgettext: Regex::new(
                r"\{\{# *dnpgettext *}}(?<domain>\s*\S.*?\s*)\|(?<context>\s*\S.*?\s*)\|(?<singular>\s*\S.*?\s*)\|(?<plural>\s*\S.*?\s*)\|(?<n>\s*\S.*?\s*)\{\{/ *dnpgettext *}}",
            )?,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::regex_collection::RegexCollection;
    use pretty_assertions::assert_str_eq;
    use regex::Regex;
    use std::fs;

    fn assert_no_captures(regex: &Regex, input: &str) {
        let mut count = 0;
        for _ in regex.captures_iter(input) {
            count += 1;
        }
        assert_eq!(0, count);
    }

    fn assert_captures(regex: &Regex, name: &str, input: &str, expected: Vec<&str>) {
        let mut count = 0;
        for captures in regex.captures_iter(input) {
            if let Some(value) = captures.name(name) {
                assert_str_eq!(expected[count], value.as_str());
                count += 1;
            }
        }
        assert_eq!(expected.len(), count);
    }

    #[test]
    fn test_mustache_gettext() {
        let gettext = RegexCollection::mustache_collection().unwrap().gettext;
        assert_no_captures(&gettext, "Hello World!");
        assert_no_captures(&gettext, "{{# not-gettext }} Some value {{/ not-gettext }}");
        assert_no_captures(&gettext, "{{# gettext }}{{/ gettext }}");
        assert_no_captures(&gettext, "{{# gettext }}        {{/ gettext }}");
        assert_no_captures(
            &gettext,
            fs::read_to_string("src/_fixtures/test_extract_from_file_content_5.mustache")
                .expect("Failed to read fixtures file")
                .as_str(),
        );

        assert_captures(
            &gettext,
            "value",
            "{{# gettext }} Some value {{/ gettext }}",
            vec![" Some value "],
        );
        assert_captures(
            &gettext,
            "value",
            "{{# gettext }}Some value{{/ gettext }}",
            vec!["Some value"],
        );
        assert_captures(
            &gettext,
            "value",
            "{{#gettext}}Some value{{/gettext}}",
            vec!["Some value"],
        );
        assert_captures(
            &gettext,
            "value",
            "{{#gettext }}Some value{{/ gettext}}",
            vec!["Some value"],
        );
        assert_captures(
            &gettext,
            "value",
            "{{# gettext}}Some value{{/gettext }}",
            vec!["Some value"],
        );
        assert_captures(
            &gettext,
            "value",
            fs::read_to_string("src/_fixtures/test_extract_from_file_content_4.mustache")
                .expect("Failed to read fixtures file")
                .as_str(),
            vec![
                " Page not found ",
                " You may want to return to <a href=\"/\">home page</a>. ",
            ],
        );
    }

    #[test]
    fn test_mustache_ngettext() {
        let ngettext = RegexCollection::mustache_collection().unwrap().ngettext;
        assert_no_captures(&ngettext, "Hello World!");
        assert_no_captures(
            &ngettext,
            "{{# not-gettext }} Some value {{/ not-gettext }}",
        );
        assert_no_captures(&ngettext, "{{# ngettext }}{{/ ngettext }}");
        assert_no_captures(&ngettext, "{{# ngettext }} single value {{/ ngettext }}");
        assert_no_captures(
            &ngettext,
            fs::read_to_string("src/_fixtures/test_extract_from_file_content_5.mustache")
                .expect("Failed to read fixtures file")
                .as_str(),
        );

        assert_captures(
            &ngettext,
            "singular",
            "{{# ngettext }} Singular | Plural | number {{/ ngettext }}",
            vec![" Singular "],
        );
        assert_captures(
            &ngettext,
            "plural",
            "{{# ngettext }} Singular | Plural | number {{/ ngettext }}",
            vec![" Plural "],
        );
        assert_captures(
            &ngettext,
            "n",
            "{{# ngettext }} Singular | Plural | number {{/ ngettext }}",
            vec![" number "],
        );
    }

    #[test]
    fn test_mustache_pgettext() {
        let pgettext = RegexCollection::mustache_collection().unwrap().pgettext;
        assert_no_captures(&pgettext, "Hello World!");
        assert_no_captures(
            &pgettext,
            "{{# not-gettext }} Some value {{/ not-gettext }}",
        );
        assert_no_captures(&pgettext, "{{# pgettext }}{{/ pgettext }}");
        assert_no_captures(&pgettext, "{{# pgettext }} single value {{/ pgettext }}");
        assert_no_captures(
            &pgettext,
            fs::read_to_string("src/_fixtures/test_extract_from_file_content_5.mustache")
                .expect("Failed to read fixtures file")
                .as_str(),
        );

        assert_captures(
            &pgettext,
            "context",
            "{{# pgettext }} Context | Value {{/ pgettext }}",
            vec![" Context "],
        );
        assert_captures(
            &pgettext,
            "value",
            "{{# pgettext }} Context | Value {{/ pgettext }}",
            vec![" Value "],
        );
    }

    #[test]
    fn test_mustache_npgettext() {
        let npgettext = RegexCollection::mustache_collection().unwrap().npgettext;
        assert_no_captures(&npgettext, "Hello World!");
        assert_no_captures(
            &npgettext,
            "{{# not-gettext }} Some value {{/ not-gettext }}",
        );
        assert_no_captures(&npgettext, "{{# npgettext }}{{/ npgettext }}");
        assert_no_captures(&npgettext, "{{# npgettext }} single value {{/ npgettext }}");
        assert_no_captures(
            &npgettext,
            fs::read_to_string("src/_fixtures/test_extract_from_file_content_5.mustache")
                .expect("Failed to read fixtures file")
                .as_str(),
        );

        assert_captures(
            &npgettext,
            "context",
            "{{# npgettext }} Context | Singular | Plural | Number {{/ npgettext }}",
            vec![" Context "],
        );
        assert_captures(
            &npgettext,
            "singular",
            "{{# npgettext }} Context | Singular | Plural | Number {{/ npgettext }}",
            vec![" Singular "],
        );
        assert_captures(
            &npgettext,
            "plural",
            "{{# npgettext }} Context | Singular | Plural | Number {{/ npgettext }}",
            vec![" Plural "],
        );
        assert_captures(
            &npgettext,
            "n",
            "{{# npgettext }} Context | Singular | Plural | Number {{/ npgettext }}",
            vec![" Number "],
        );
    }

    #[test]
    fn test_mustache_dgettext() {
        let dgettext = RegexCollection::mustache_collection().unwrap().dgettext;
        assert_no_captures(&dgettext, "Hello World!");
        assert_no_captures(
            &dgettext,
            "{{# not-gettext }} Some value {{/ not-gettext }}",
        );
        assert_no_captures(&dgettext, "{{# dgettext }}{{/ dgettext }}");
        assert_no_captures(&dgettext, "{{# dgettext }} single value {{/ dgettext }}");
        assert_no_captures(
            &dgettext,
            fs::read_to_string("src/_fixtures/test_extract_from_file_content_5.mustache")
                .expect("Failed to read fixtures file")
                .as_str(),
        );

        assert_captures(
            &dgettext,
            "domain",
            "{{# dgettext }} Domain | Value {{/ dgettext }}",
            vec![" Domain "],
        );
        assert_captures(
            &dgettext,
            "value",
            "{{# dgettext }} Domain | Value {{/ dgettext }}",
            vec![" Value "],
        );
    }

    #[test]
    fn test_mustache_dngettext() {
        let dngettext = RegexCollection::mustache_collection().unwrap().dngettext;
        assert_no_captures(&dngettext, "Hello World!");
        assert_no_captures(
            &dngettext,
            "{{# not-gettext }} Some value {{/ not-gettext }}",
        );
        assert_no_captures(&dngettext, "{{# dngettext }}{{/ dngettext }}");
        assert_no_captures(&dngettext, "{{# dngettext }} single value {{/ dngettext }}");
        assert_no_captures(
            &dngettext,
            fs::read_to_string("src/_fixtures/test_extract_from_file_content_5.mustache")
                .expect("Failed to read fixtures file")
                .as_str(),
        );

        assert_captures(
            &dngettext,
            "domain",
            "{{# dngettext }} Domain | Singular | Plural | Number {{/ dngettext }}",
            vec![" Domain "],
        );
        assert_captures(
            &dngettext,
            "singular",
            "{{# dngettext }} Domain | Singular | Plural | Number {{/ dngettext }}",
            vec![" Singular "],
        );
        assert_captures(
            &dngettext,
            "plural",
            "{{# dngettext }} Domain | Singular | Plural | Number {{/ dngettext }}",
            vec![" Plural "],
        );
        assert_captures(
            &dngettext,
            "n",
            "{{# dngettext }} Domain | Singular | Plural | Number {{/ dngettext }}",
            vec![" Number "],
        );
    }

    #[test]
    fn test_mustache_dpgettext() {
        let dpgettext = RegexCollection::mustache_collection().unwrap().dpgettext;
        assert_no_captures(&dpgettext, "Hello World!");
        assert_no_captures(
            &dpgettext,
            "{{# not-gettext }} Some value {{/ not-gettext }}",
        );
        assert_no_captures(&dpgettext, "{{# dpgettext }}{{/ dpgettext }}");
        assert_no_captures(&dpgettext, "{{# dpgettext }} single value {{/ dpgettext }}");
        assert_no_captures(
            &dpgettext,
            fs::read_to_string("src/_fixtures/test_extract_from_file_content_5.mustache")
                .expect("Failed to read fixtures file")
                .as_str(),
        );

        assert_captures(
            &dpgettext,
            "domain",
            "{{# dpgettext }} Domain | Context | Value {{/ dpgettext }}",
            vec![" Domain "],
        );
        assert_captures(
            &dpgettext,
            "context",
            "{{# dpgettext }} Domain | Context | Value {{/ dpgettext }}",
            vec![" Context "],
        );
        assert_captures(
            &dpgettext,
            "value",
            "{{# dpgettext }} Domain | Context | Value {{/ dpgettext }}",
            vec![" Value "],
        );
    }

    #[test]
    fn test_mustache_dnpgettext() {
        let dnpgettext = RegexCollection::mustache_collection().unwrap().dnpgettext;
        assert_no_captures(&dnpgettext, "Hello World!");
        assert_no_captures(
            &dnpgettext,
            "{{# not-gettext }} Some value {{/ not-gettext }}",
        );
        assert_no_captures(&dnpgettext, "{{# dnpgettext }}{{/ dnpgettext }}");
        assert_no_captures(
            &dnpgettext,
            "{{# dnpgettext }} single value {{/ dnpgettext }}",
        );
        assert_no_captures(
            &dnpgettext,
            fs::read_to_string("src/_fixtures/test_extract_from_file_content_5.mustache")
                .expect("Failed to read fixtures file")
                .as_str(),
        );

        assert_captures(
            &dnpgettext,
            "domain",
            "{{# dnpgettext }} Domain | Context | Singular | Plural | Number {{/ dnpgettext }}",
            vec![" Domain "],
        );
        assert_captures(
            &dnpgettext,
            "context",
            "{{# dnpgettext }} Domain | Context | Singular | Plural | Number {{/ dnpgettext }}",
            vec![" Context "],
        );
        assert_captures(
            &dnpgettext,
            "singular",
            "{{# dnpgettext }} Domain | Context | Singular | Plural | Number {{/ dnpgettext }}",
            vec![" Singular "],
        );
        assert_captures(
            &dnpgettext,
            "plural",
            "{{# dnpgettext }} Domain | Context | Singular | Plural | Number {{/ dnpgettext }}",
            vec![" Plural "],
        );
        assert_captures(
            &dnpgettext,
            "n",
            "{{# dnpgettext }} Domain | Context | Singular | Plural | Number {{/ dnpgettext }}",
            vec![" Number "],
        );
    }
}
