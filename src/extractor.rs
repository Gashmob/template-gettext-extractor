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

use crate::cli::Cli;
use crate::messages::Message;
use crate::regex_collection::RegexCollection;
use anyhow::Error;
use regex::{Captures, Match};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::thread;
use std::thread::JoinHandle;
use vfs::VfsPath;

fn extract_gettext(messages: &mut Arc<Mutex<HashSet<Message>>>, captures: Captures) {
    if let Some(value) = captures.name("value") {
        messages
            .lock()
            .unwrap()
            .insert(Message::Gettext(value.as_str().trim().to_string()));
    }
}

fn extract_ngettext(messages: &mut Arc<Mutex<HashSet<Message>>>, captures: Captures) {
    let singular = captures.name("singular");
    let plural = captures.name("plural");
    match (singular, plural) {
        (Some(singular), Some(plural)) => messages.lock().unwrap().insert(Message::NGettext(
            singular.as_str().trim().to_string(),
            plural.as_str().trim().to_string(),
        )),
        _ => true,
    };
}

fn extract_pgettext(messages: &mut Arc<Mutex<HashSet<Message>>>, captures: Captures) {
    let context = captures.name("context");
    let value = captures.name("value");
    match (context, value) {
        (Some(context), Some(value)) => messages.lock().unwrap().insert(Message::PGettext(
            context.as_str().trim().to_string(),
            value.as_str().trim().to_string(),
        )),
        _ => true,
    };
}

fn extract_npgettext(messages: &mut Arc<Mutex<HashSet<Message>>>, captures: Captures) {
    let context = captures.name("context");
    let singular = captures.name("singular");
    let plural = captures.name("plural");
    match (context, singular, plural) {
        (Some(context), Some(singular), Some(plural)) => {
            messages.lock().unwrap().insert(Message::NPGettext(
                context.as_str().trim().to_string(),
                singular.as_str().trim().to_string(),
                plural.as_str().trim().to_string(),
            ))
        }
        _ => true,
    };
}

fn extract_no_domain_from_file_content(
    file_content: String,
    messages: &mut Arc<Mutex<HashSet<Message>>>,
    regex_collection: &RegexCollection,
) -> anyhow::Result<()> {
    for captures in regex_collection.gettext.captures_iter(&file_content) {
        extract_gettext(messages, captures);
    }

    for captures in regex_collection.ngettext.captures_iter(&file_content) {
        extract_ngettext(messages, captures);
    }

    for captures in regex_collection.pgettext.captures_iter(&file_content) {
        extract_pgettext(messages, captures);
    }

    for captures in regex_collection.npgettext.captures_iter(&file_content) {
        extract_npgettext(messages, captures);
    }

    Ok(())
}

fn should_skip_domain(captured_domain: Option<Match>, domain: &String) -> bool {
    match captured_domain {
        Some(captured) => captured.as_str().trim() != domain,
        None => true,
    }
}

fn extract_domain_from_file_content(
    file_content: String,
    messages: &mut Arc<Mutex<HashSet<Message>>>,
    regex_collection: &RegexCollection,
    domain: String,
) -> anyhow::Result<()> {
    for captures in regex_collection.dgettext.captures_iter(&file_content) {
        if should_skip_domain(captures.name("domain"), &domain) {
            continue;
        }
        extract_gettext(messages, captures);
    }

    for captures in regex_collection.dngettext.captures_iter(&file_content) {
        if should_skip_domain(captures.name("domain"), &domain) {
            continue;
        }
        extract_ngettext(messages, captures);
    }

    for captures in regex_collection.dpgettext.captures_iter(&file_content) {
        if should_skip_domain(captures.name("domain"), &domain) {
            continue;
        }
        extract_pgettext(messages, captures);
    }

    for captures in regex_collection.dnpgettext.captures_iter(&file_content) {
        if should_skip_domain(captures.name("domain"), &domain) {
            continue;
        }
        extract_npgettext(messages, captures);
    }

    Ok(())
}

fn extract_from_file_content(
    file_content: String,
    messages: &mut Arc<Mutex<HashSet<Message>>>,
    regex_collection: &RegexCollection,
    domain: Option<String>,
) -> anyhow::Result<()> {
    match domain {
        Some(domain) => {
            extract_domain_from_file_content(file_content, messages, regex_collection, domain)
        }
        None => extract_no_domain_from_file_content(file_content, messages, regex_collection),
    }
}

fn write_messages(
    messages: Arc<Mutex<HashSet<Message>>>,
    current_dir: Arc<VfsPath>,
    output_file: String,
) -> anyhow::Result<()> {
    let file_path = current_dir.join(output_file)?;
    let mut file = if !file_path.is_file()? {
        file_path.create_file()?
    } else {
        file_path.append_file()?
    };

    let mut messages: Vec<Message> = messages.lock().unwrap().clone().into_iter().collect();
    messages.sort();
    let messages_to_write: Vec<String> = messages
        .iter()
        .map(|message| message.to_po_string())
        .collect();

    write!(file, "{}", messages_to_write.join("\n").as_str())?;
    Ok(())
}

pub fn extract(cli: Cli, current_dir: VfsPath) -> anyhow::Result<()> {
    let messages: Arc<Mutex<HashSet<Message>>> = Arc::new(Mutex::new(HashSet::new()));

    let regex_collection = Arc::new(RegexCollection::mustache_collection()?);
    let current_dir = Arc::new(current_dir);

    let mut join_handles: Vec<JoinHandle<anyhow::Result<()>>> = vec![];
    for input_file in cli.input_files {
        let mut thread_messages = messages.clone();
        let thread_current_dir = current_dir.clone();
        let thread_regex_collection = regex_collection.clone();
        let domain = cli.domain.clone();
        let join_handle = thread::spawn(move || -> anyhow::Result<()> {
            let file_path = thread_current_dir.join(input_file)?;
            let file_content = file_path.read_to_string()?;

            extract_from_file_content(
                file_content,
                &mut thread_messages,
                &thread_regex_collection,
                domain,
            )
        });
        join_handles.push(join_handle);
    }

    for join_handle in join_handles {
        let _ = join_handle
            .join()
            .map_err(|_| Error::msg("Failed to join thread"))?;
    }

    write_messages(messages, current_dir, cli.output_file)
}

#[cfg(test)]
mod tests {
    use crate::cli::Cli;
    use crate::extractor::{extract, write_messages};
    use crate::messages::Message;
    use pretty_assertions::assert_str_eq;
    use std::collections::HashSet;
    use std::fs;
    use std::sync::{Arc, Mutex};
    use vfs::{MemoryFS, VfsPath};

    #[test]
    fn test_write_messages_0() -> anyhow::Result<()> {
        let mut messages = HashSet::new();
        messages.insert(Message::Gettext("Some value".to_string()));
        let root: VfsPath = MemoryFS::new().into();
        let output_file = root.join("messages.pot")?;
        write_messages(
            Arc::new(Mutex::new(messages)),
            Arc::new(root),
            "messages.pot".to_string(),
        )?;
        assert_str_eq!(
            fs::read_to_string("src/_fixtures/test_write_messages_0.pot")
                .expect("Failed to read fixtures file"),
            output_file.read_to_string()?
        );
        Ok(())
    }

    #[test]
    fn test_write_messages_1() -> anyhow::Result<()> {
        let mut messages = HashSet::new();
        messages.insert(Message::Gettext("Page not found".to_string()));
        messages.insert(Message::Gettext(
            "You may want to return to <a href=\"/\">home page</a>.".to_string(),
        ));
        let root: VfsPath = MemoryFS::new().into();
        let output_file = root.join("messages.pot")?;
        write_messages(
            Arc::new(Mutex::new(messages)),
            Arc::new(root),
            "messages.pot".to_string(),
        )?;
        assert_str_eq!(
            fs::read_to_string("src/_fixtures/test_write_messages_1.pot")
                .expect("Failed to read fixtures file"),
            output_file.read_to_string()?
        );
        Ok(())
    }

    #[test]
    fn test_extract() -> anyhow::Result<()> {
        let root: VfsPath = MemoryFS::new().into();
        let output_file = root.join("messages.pot")?;
        write!(
            root.join("test_extract_from_file_content_4.mustache")?
                .create_file()?,
            "{}",
            fs::read_to_string("src/_fixtures/test_extract_from_file_content_4.mustache")
                .expect("Failed to read fixtures file")
        )?;
        write!(
            root.join("test_extract_from_file_content_5.mustache")?
                .create_file()?,
            "{}",
            fs::read_to_string("src/_fixtures/test_extract_from_file_content_5.mustache")
                .expect("Failed to read fixtures file")
        )?;
        write!(
            root.join("some_file.mustache")?.create_file()?,
            "{}",
            "{{#gettext}}Some value{{/gettext}}"
        )?;
        extract(
            Cli {
                input_files: vec![
                    "test_extract_from_file_content_4.mustache".to_string(),
                    "test_extract_from_file_content_4.mustache".to_string(),
                    "test_extract_from_file_content_5.mustache".to_string(),
                    "some_file.mustache".to_string(),
                ],
                output_file: "messages.pot".to_string(),
                domain: None,
            },
            root,
        )?;

        assert_str_eq!(
            fs::read_to_string("src/_fixtures/test_extract.pot")
                .expect("Failed to read fixtures file"),
            output_file.read_to_string()?
        );

        Ok(())
    }

    #[test]
    fn test_extract_variety_without_domain() -> anyhow::Result<()> {
        let root: VfsPath = MemoryFS::new().into();
        let output_file = root.join("messages.pot")?;
        write!(
            root.join("test_extract_variety.mustache")?.create_file()?,
            "{}",
            fs::read_to_string("src/_fixtures/test_extract_variety.mustache")
                .expect("Failed to read fixtures file")
        )?;
        extract(
            Cli {
                input_files: vec!["test_extract_variety.mustache".to_string()],
                output_file: "messages.pot".to_string(),
                domain: None,
            },
            root,
        )?;

        assert_str_eq!(
            fs::read_to_string("src/_fixtures/test_extract_variety_without_domain.pot")
                .expect("Failed to read fixtures file"),
            output_file.read_to_string()?
        );

        Ok(())
    }

    #[test]
    fn test_extract_variety_with_domain() -> anyhow::Result<()> {
        let root: VfsPath = MemoryFS::new().into();
        let output_file = root.join("messages.pot")?;
        write!(
            root.join("test_extract_variety.mustache")?.create_file()?,
            "{}",
            fs::read_to_string("src/_fixtures/test_extract_variety.mustache")
                .expect("Failed to read fixtures file")
        )?;
        extract(
            Cli {
                input_files: vec!["test_extract_variety.mustache".to_string()],
                output_file: "messages.pot".to_string(),
                domain: Some("errors".to_string()),
            },
            root,
        )?;

        assert_str_eq!(
            fs::read_to_string("src/_fixtures/test_extract_variety_with_domain.pot")
                .expect("Failed to read fixtures file"),
            output_file.read_to_string()?
        );

        Ok(())
    }

    #[test]
    fn test_extract_domain() -> anyhow::Result<()> {
        let root: VfsPath = MemoryFS::new().into();
        let output_file = root.join("messages.pot")?;
        write!(
            root.join("test_extract_domain.mustache")?.create_file()?,
            "{}",
            fs::read_to_string("src/_fixtures/test_extract_domain.mustache")
                .expect("Failed to read fixtures file")
        )?;
        extract(
            Cli {
                input_files: vec!["test_extract_domain.mustache".to_string()],
                output_file: "messages.pot".to_string(),
                domain: Some("other_domain".to_string()),
            },
            root,
        )?;

        assert_str_eq!(
            fs::read_to_string("src/_fixtures/test_extract_domain.pot")
                .expect("Failed to read fixtures file"),
            output_file.read_to_string()?
        );

        Ok(())
    }
}
