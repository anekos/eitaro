
use std::io::{BufWriter, Error as IOError, stdout, Write};
use std::path::Path;

use clap::Parser;

use crate::dictionary::{Dictionary, Entry, Text};
use crate::errors::AppError;



#[derive(Debug, Parser)]
pub struct Opt {
    /// Word
    word: String,
}

pub fn lookup<T: AsRef<Path>>(opt: Opt, dictionary_path: &T) -> Result<(), AppError> {
    let mut dic = Dictionary::new(dictionary_path);
    let found = dic.get_smart(opt.word.trim())?.ok_or(AppError::NotFound)?;
    print(found)?;
    Ok(())
}

fn print(entries: Vec<Entry>) -> Result<(), AppError> {
    fn span<W: Write>(out: &mut W, name: &'static str, text: &str) -> Result<(), IOError> {
        write!(out, "<span class=\"eitaro-definition eitaro-def-{}\">{}</span>", name, escape(text))
    }

    fn color_key<W: Write>(out: &mut W, key: &str) -> Result<(), IOError> {
        span(out, "key", key)
    }

    fn color<W: Write>(out: &mut W, text: &Text) -> Result<(), IOError> {
        use self::Text::*;

        match text {
            Annot(s) => span(out, "annotation", s),
            Class(s) => span(out, "class", s),
            Countability(c) => span(out, "countability", &format!("{}", c)),
            Definition(s) => span(out, "definition", s),
            Error(s) => span(out, "error", s),
            Etymology(s) => span(out, "etymology", s),
            Example(s) => span(out, "example", s),
            Information(s) => span(out, "information", s),
            Note(s) => span(out, "note", s),
            Tag(s) => span(out, "tag", s),
            Word(s) => color_key(out, s),
        }
    }

    let out = stdout();
    let out = out.lock();
    let mut out = BufWriter::new(out);

    for entry in entries {
        writeln!(out, "<h1 class=\"eitaro-term\">{}</h1>", escape(&entry.key))?;

        writeln!(out, "<ol>")?;

        for definition in &entry.definitions {
            write!(out, "  <li>")?;
            for (index, text) in definition.content.iter().enumerate() {
                if 0 < index {
                    write!(out, " ")?;
                }
                color(&mut out, text)?;
            }
            writeln!(out, "  </li>")?;
        }

        writeln!(out, "</ol>")?;
    }

    Ok(())
}


/// Escape text for HTML (Same rules as askama_escape 0.2)
fn escape(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '<' => result.push_str("&lt;"),
            '>' => result.push_str("&gt;"),
            '&' => result.push_str("&amp;"),
            '"' => result.push_str("&quot;"),
            '\'' => result.push_str("&#x27;"),
            '/' => result.push_str("&#x2f;"),
            c => result.push(c),
        }
    }
    result
}

#[cfg(test)]#[test]
fn test_escape() {
    assert_eq!(escape("<&>"), "&lt;&amp;&gt;");
    assert_eq!(escape("cat-o'-nine-tails"), "cat-o&#x27;-nine-tails");
    assert_eq!(escape("\"a/b\" 猫"), "&quot;a&#x2f;b&quot; 猫");
}
