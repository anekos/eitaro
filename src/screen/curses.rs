
use std::io::{stdout, Stdout, Write};
use std::process::exit;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use clap::Parser;
use crossterm::cursor::{self, MoveTo};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use crossterm::style::{Attribute, Color, Colors, Print, SetAttribute, SetColors};
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{execute, queue};

use crate::dictionary::{Entry, Text};



const FACES: [&str;6] = ["(ﾟДﾟ)" , "( ﾟД)" , "(  ﾟ)" , "(   )" , "(ﾟ  )" , "(Дﾟ )"];


#[derive(Parser, Debug)]
pub struct Opt {
    /// Enable kuru-kuru head
    #[arg(short, long)]
    kuru: bool,
}


struct Screen {
    out: Stdout,
}

impl Screen {
    fn initialize() -> std::io::Result<Self> {
        let mut out = stdout();
        terminal::enable_raw_mode()?;
        execute!(out, EnterAlternateScreen, cursor::Hide)?;
        Ok(Screen { out })
    }

    fn set_colors(&mut self, fg: Color, bg: Color) {
        let _ = queue!(self.out, SetColors(Colors::new(fg, bg)));
    }

    fn set_bold(&mut self, bold: bool) {
        let attr = if bold { Attribute::Bold } else { Attribute::NormalIntensity };
        let _ = queue!(self.out, SetAttribute(attr));
    }

    /// Print text. "\n" moves to the beginning of the next line (raw mode does not do it).
    fn addstr<T: AsRef<str>>(&mut self, text: T) {
        let text = text.as_ref();
        for (index, line) in text.split('\n').enumerate() {
            if 0 < index {
                let _ = queue!(self.out, Clear(ClearType::UntilNewLine), Print("\r\n"));
            }
            let _ = queue!(self.out, Print(line));
        }
    }

    fn move_rc(&mut self, row: i32, col: i32) {
        if 0 <= row && 0 <= col {
            let _ = queue!(self.out, MoveTo(col as u16, row as u16));
        }
    }

    fn clear(&mut self) {
        let _ = queue!(self.out, SetAttribute(Attribute::Reset), Clear(ClearType::All), MoveTo(0, 0));
    }

    fn clear_line(&mut self) {
        let _ = queue!(self.out, Clear(ClearType::CurrentLine));
    }

    fn refresh(&mut self) {
        let _ = self.out.flush();
    }

    /// (row, col)
    fn get_cursor_rc(&mut self) -> (i32, i32) {
        self.refresh();
        cursor::position().map(|(col, row)| (i32::from(row), i32::from(col))).unwrap_or((0, 0))
    }

    fn get_input(&mut self) -> Option<char> {
        while event::poll(Duration::from_millis(0)).unwrap_or(false) {
            if let Ok(Event::Key(KeyEvent { code: KeyCode::Char(c), kind: KeyEventKind::Press, .. })) = event::read() {
                return Some(c);
            }
        }
        None
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(self.out, SetAttribute(Attribute::Reset), cursor::Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}


// The 8 basic colors of curses
#[allow(non_upper_case_globals)]
mod color {
    use crossterm::style::Color;

    pub const Black: Color = Color::Black;
    pub const Red: Color = Color::DarkRed;
    pub const Green: Color = Color::DarkGreen;
    pub const Yellow: Color = Color::DarkYellow;
    pub const Blue: Color = Color::DarkBlue;
    pub const Magenta: Color = Color::DarkMagenta;
    pub const Cyan: Color = Color::DarkCyan;
    pub const White: Color = Color::Grey;
}


pub fn main(rx: &Receiver<Option<Vec<Entry>>>, opt: Opt, bind_to: &str) {
    use self::color::*;

    fn color_key(out: &mut Screen, key: &str) {
        out.set_colors(Black, Yellow);
        out.set_bold(true);
        out.addstr(key);
        out.addstr("\n");
        out.set_bold(false);
    }

    fn color(out: &mut Screen, text: &Text) {
        use self::Text::*;

        fn write(out: &mut Screen, text: &str, (fg, bg): (Color, Color), bold: bool) {
            out.set_colors(fg, bg);
            if bold {
                out.set_bold(true);
            }
            out.addstr(text);
            if bold {
                out.set_bold(false);
            }
        }

        match text {
            Annot(s) => write(out, s, (Yellow, Black), false),
            Countability(c) => write(out, &c.to_string(), (Yellow, Black), false),
            Class(s) => write(out, s, (Blue, Black), false),
            Definition(s) => write(out, s, (White, Black), true),
            Error(s) => write(out, s, (Red, Black), true),
            Etymology(s) => {
                write(out, "語源 ", (Magenta, Black), true);
                write(out, s, (White, Black), false);
            },
            Example(s) => write(out, s, (Green, Black), false),
            Information(s) => write(out, s, (Cyan, Black), false),
            Note(s) => write(out, s, (White, Black), false),
            Tag(s) => write(out, s, (Red, Black), false),
            Word(s) => write(out, s, (Black, Yellow), false),
        }
    }

    // DO NOT REMOVE THIS BLOCK (Screen should finalize)
    {
        let mut out = match Screen::initialize() {
            Ok(out) => out,
            Err(_) => return,
        };

        out.clear();
        out.set_colors(Black, White);
        out.addstr(concat!(env!("CARGO_PKG_NAME"), " v", env!("CARGO_PKG_VERSION")));
        out.set_colors(White, Black);
        out.addstr(format!("\non {}", bind_to));
        out.addstr("\n\npress q to quit");
        out.refresh();

        let timeout = Duration::from_millis(100);
        let mut face_index = 0;
        let mut face_col = 0;
        let mut face_back = false;
        let mut rc = (0, 0);
        let mut bullets = vec![];

        loop {
            let screen_size = terminal::size().ok();

            while let Ok(entries) = rx.recv_timeout(timeout) {
                out.clear();
                if let Some(entries) = entries {
                    for entry in entries {
                        color_key(&mut out, &entry.key);
                        for definition in &entry.definitions {
                            for (index, text) in definition.content.iter().enumerate() {
                                if 0 < index {
                                    out.addstr(" ");
                                }
                                color(&mut out, text);
                            }
                            out.addstr("\n");
                        }
                    }
                } else {
                    out.set_colors(White, Red);
                    out.set_bold(true);
                    out.addstr("Not Found");
                    out.set_bold(false);
                }
                rc = out.get_cursor_rc();
                out.refresh();
            }

            if let Some(input) = out.get_input() {
                match input {
                    ' ' if opt.kuru => bullets.push((face_col + 2, 0)),
                    'q' => break,
                    _ => (),
                }
            }

            // Kuru-Kuru Face
            if opt.kuru {
                if let Some((cols, rows)) = screen_size {
                    let (rows, cols) = (i32::from(rows), i32::from(cols));
                    let (row, _col) = rc;

                    if !bullets.is_empty() {
                        for (bc, br) in &mut bullets {
                            out.move_rc(rows - *br - 1, *bc);
                            out.addstr(" ");
                            if *br < rows {
                                *br += 1;
                            }
                            if *br < rows {
                                out.move_rc(rows - *br - 1, *bc);
                                out.addstr("o");
                            }
                        }
                        bullets.retain(|(_, r)| *r < rows);
                    }

                    if rows <= row + 1 {
                        out.refresh();
                        continue;
                    }

                    out.set_colors(White, Black);
                    out.move_rc(rows - 1, face_col);
                    out.clear_line();
                    out.addstr(FACES[face_index]);
                    out.refresh();

                    face_col += if face_back { -1 } else { 1 };
                    if cols - 6 < face_col || face_col == 0 {
                        face_back = !face_back;
                    }
                    {
                        #![allow(clippy::collapsible_if)]
                        face_index = if face_back {
                            if face_index == 0 { FACES.len() - 1 } else { face_index - 1 }
                        } else {
                            if FACES.len() - 1 <= face_index { 0 } else { face_index + 1 }
                        };
                    }
                }
            }
        }

        out.clear();
        out.refresh();
    }

    exit(0);
}
