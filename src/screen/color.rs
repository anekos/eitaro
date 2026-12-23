
use std::io::{Error as IOError, Write};
use std::sync::mpsc::Receiver;

use crate::ansi::*;

use crate::dictionary::{Entry, Text};
use crate::errors::AppResultU;
use crate::pager::with_pager;



pub fn main(rx: Receiver<Option<Vec<Entry>>>) -> AppResultU {
    for entries in rx {
        if let Some(entries) = entries {
            print(entries)?
        } else {
            print_not_found();
        }
    }
    Ok(())
}

pub fn print(entries: Vec<Entry>) -> AppResultU {
    fn color_key<W: Write>(out: &mut W, key: &str) -> Result<(), IOError> {
        writeln!(out, "{}", paint(&[BLACK, ON_YELLOW, BOLD], key))
    }

    fn color<W: Write>(out: &mut W, text: &Text) -> Result<(), IOError> {
        use self::Text::*;

        match text {
            Annot(s) => write!(out, "{}", paint(&[YELLOW], s)),
            Class(s) => write!(out, "{}", paint(&[BLUE], s)),
            Countability(c) => write!(out, "{}", paint(&[YELLOW, BOLD], c)),
            Definition(s) => write!(out, "{}", paint(&[WHITE, BOLD], s)),
            Error(s) => write!(out, "{}", paint(&[RED, BOLD], s)),
            Etymology(s) => write!(out, "{} {}", paint(&[MAGENTA, BOLD], "語源"), s),
            Example(s) => write!(out, "{}", paint(&[GREEN], s)),
            Information(s) => write!(out, "{}", paint(&[CYAN], s)),
            Note(s) => write!(out, "{}", s),
            Tag(s) => write!(out, "{}", paint(&[RED, BOLD], s)),
            Word(s) => color_key(out, s),
        }
    }

    with_pager(|out| {
        for entry in entries {
            color_key(out, &entry.key)?;
            for definition in &entry.definitions {
                for (index, text) in definition.content.iter().enumerate() {
                    if 0 < index {
                        write!(out, " ")?;
                    }
                    color(out, text)?;
                }
                writeln!(out)?;
            }
        }
        Ok(())
    })
}

pub fn print_not_found() {
    println!("{}", paint(&[BLACK, ON_RED], "Not Found"));
}
