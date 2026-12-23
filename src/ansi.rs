
//! Minimal ANSI SGR helpers (emit the same escape sequences as `deco`)

use std::fmt;



pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";

pub const BLACK: &str = "\x1b[30m";
pub const RED: &str = "\x1b[31m";
pub const GREEN: &str = "\x1b[32m";
pub const YELLOW: &str = "\x1b[33m";
pub const BLUE: &str = "\x1b[34m";
pub const MAGENTA: &str = "\x1b[35m";
pub const CYAN: &str = "\x1b[36m";
pub const WHITE: &str = "\x1b[37m";

pub const ON_BLACK: &str = "\x1b[40m";
pub const ON_RED: &str = "\x1b[41m";
pub const ON_YELLOW: &str = "\x1b[43m";


/// `styles` を順に出力してから `content` を出力し、最後にリセットする
pub struct Painted<'a, D: fmt::Display> {
    styles: &'a [&'static str],
    content: D,
}

pub fn paint<'a, D: fmt::Display>(styles: &'a [&'static str], content: D) -> Painted<'a, D> {
    Painted { styles, content }
}

impl<'a, D: fmt::Display> fmt::Display for Painted<'a, D> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for style in self.styles {
            f.write_str(style)?;
        }
        write!(f, "{}{}", self.content, RESET)
    }
}



#[cfg(test)]#[test]
fn test_paint() {
    assert_eq!(paint(&[BLACK, ON_YELLOW, BOLD], "cat").to_string(), "\x1b[30m\x1b[43m\x1b[1mcat\x1b[0m");
    assert_eq!(paint(&[], 'c').to_string(), "c\x1b[0m");
}
