
use std::fmt::Write;
use std::path::PathBuf;
use std::process::exit;
use std::sync::mpsc::{SyncSender, Receiver};
use std::thread::{self, sleep};
use std::time::Duration;

use clap::Parser;
use closet::clone_army;
use gdk4_x11::{X11Display, X11Surface};
use gtk::gdk;
use gtk::glib::{self, markup_escape_text, Propagation};
use gtk::glib::translate::IntoGlib;
use gtk::prelude::*;
use gtk::{CssProvider, EventControllerKey, PropagationPhase, ScrolledWindow};

use crate::delay::Delay;
use crate::dictionary::{Definition, Dictionary, Entry, Text};



#[derive(Parser, Debug)]
#[command(name = "server-gui")]
pub struct Opt {
    /// Font name
    #[arg(short = 'f', long = "font-name")]
    pub font_name: Option<String>,
    /// Font size
    #[arg(short = 's', long = "font-size")]
    pub font_size: Option<f64>,
    /// Window Role (X11 only)
    #[arg(short = 'r', long = "role")]
    pub role: Option<String>,
}


pub fn main(tx: SyncSender<Option<Vec<Entry>>>, rx: Receiver<Option<Vec<Entry>>>, opt: Opt, dictionary_path: PathBuf) {
    // WM_CLASS = ("eitaro", "eitaro")
    glib::set_prgname(Some("eitaro"));
    gtk::init().unwrap();

    let display = gdk::Display::default().expect("Failed to open display");
    if let Some(display) = display.downcast_ref::<X11Display>() {
        display.set_program_class("eitaro");
    }

    let window = gtk::Window::new();
    window.set_widget_name("application");
    window.set_title(Some("eitaro"));

    // GTK4 has no `set_role`, so set WM_WINDOW_ROLE directly on X11
    let role = opt.role.clone().unwrap_or_else(|| "eitaro".to_owned());
    window.connect_realize(move |window| {
        if let Some(surface) = window.surface().and_then(|it| it.downcast::<X11Surface>().ok()) {
            surface.set_utf8_property("WM_WINDOW_ROLE", Some(&role));
        }
    });

    let scroller = ScrolledWindow::new();
    scroller.set_widget_name("scroller");
    scroller.set_focusable(true);
    window.set_child(Some(&scroller));

    let vbox = gtk::Box::new(gtk::Orientation::Vertical, 2);

    // Hidden until `/` is pressed
    let entry = gtk::Entry::new();
    entry.set_visible(false);
    vbox.append(&entry);

    let label = gtk::Label::new(None);
    label.set_widget_name("label");
    label.set_wrap(true);
    label.set_selectable(true);
    label.set_vexpand(true);
    vbox.append(&label);

    scroller.set_child(Some(&vbox));

    let css_provider = CssProvider::new();
    css_provider.load_from_data("#label { background-color: #004040; }");
    gtk::style_context_add_provider_for_display(&display, &css_provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);

    window.present();
    scroller.grab_focus();

    connect_events(&window, &scroller, &entry, dictionary_path, tx);

    let font_size = opt.font_size.unwrap_or(13.0);
    let context = glib::MainContext::default();

    loop {
        while context.iteration(false) {}

        for entries in rx.try_iter().flatten() {
            let mut content = format!(r#"<span font="{}""#, font_size);
            if let Some(font_name) = &opt.font_name {
                write!(content, r#"face="{}""#, font_name).unwrap();
            }
            write!(content, ">").unwrap();
            markup_entries(&mut content, &entries);
            write!(content, "</span>").unwrap();
            label.set_markup(&content);
        }

        sleep(Duration::from_millis(1));
    }
}

fn markup_entries(out: &mut String, entries: &[Entry]) {
    for entry in entries {
        color(out, &entry.key, "black", Some("yellow"), true);
        writeln!(out).unwrap();

        for definition in &entry.definitions {
            markup_definition(out, definition);
            writeln!(out).unwrap();
        }
    }
}

fn markup_definition(out: &mut String, definition: &Definition) {
    for (index, text) in definition.content.iter().enumerate() {
        if 0 < index {
            write!(out, " ").unwrap();
        }
        markup_text(out, text);
    }
}

fn markup_text(out: &mut String, text: &Text) {
    use self::Text::*;

    match &text {
        Annot(s) => color(out, s, "yellow", None, false),
        Countability(c) => color(out, &c.to_string(), "yellow", None, false),
        Class(s) => color(out, s, "lightblue", None, false),
        Definition(s) => color(out, s, "white", None, true),
        Error(s) => color(out, s, "red", None, true),
        Etymology(s) => {
            color(out, "語源 ", "magenta", None, true);
            color(out, s, "white", None, false);
        },
        Example(s) => color(out, s, "lightgreen", None, false),
        Information(s) => color(out, s, "cyan", None, false),
        Note(s) => color(out, s, "white", None, false),
        Tag(s) => color(out, s, "orangered", None, false),
        Word(s) => color(out, s, "black", Some("yellow"), false),
    }

}

fn color(out: &mut String, s: &str, fg: &str, bg: Option<&str>, bold: bool) {
    write!(out, r#"<span foreground="{}""#, fg).unwrap();
    if let Some(bg) = bg {
        write!(out, r#" background="{}""#, bg).unwrap();
    }
    if bold {
        write!(out, r#" weight="bold""#).unwrap();
    }
    write!(out, r#">{}</span>"#, markup_escape_text(s)).unwrap();
}

fn connect_events(window: &gtk::Window, scroller: &ScrolledWindow, entry: &gtk::Entry, dictionary_path: PathBuf, tx: SyncSender<Option<Vec<Entry>>>) {
    let delay = Delay::new(Duration::from_millis(250));

    window.connect_close_request(|_| exit(0));

    // Capture phase: handle Return/Escape before the entry's inner text widget does
    let entry_keys = EventControllerKey::new();
    entry_keys.set_propagation_phase(PropagationPhase::Capture);
    entry_keys.connect_key_pressed(clone_army!([scroller, entry] move |_, key, _, _| {
        match &*to_key_string(key) {
            "Return" | "Escape" => {
                if entry.text().is_empty() {
                    entry.set_visible(false);
                    scroller.grab_focus();
                } else {
                    entry.set_text("");
                }
                Propagation::Stop
            },
            _ => Propagation::Proceed,
        }
    }));
    entry.add_controller(entry_keys);

    entry.connect_changed(move |entry| {
        let query = entry.text();
        if query.is_empty() {
            return;
        }
        if let Ok(entries) = Dictionary::get_word(&dictionary_path, &query) {
            thread::spawn(clone_army!([tx, delay] move || {
                if delay.wait() {
                    tx.send(entries).unwrap()
                }
            }));
        }
    });

    let scroller_keys = EventControllerKey::new();
    scroller_keys.connect_key_pressed(clone_army!([scroller, entry] move |_, key, _, _| {
        match &*to_key_string(key) {
            "q" | "Escape" => exit(0),
            "j" | "Down" => scroll(&scroller, false),
            "k" | "Up" => scroll(&scroller, true),
            "slash" => {
                entry.set_visible(true);
                entry.grab_focus();
            },
            _ => (),
        }
        Propagation::Proceed
    }));
    scroller.add_controller(scroller_keys);
}

fn scroll(window: &ScrolledWindow, up: bool) {
    let adj = window.vadjustment();
    let mut page_size = adj.page_size();
    if up {
        page_size *= -1.0;
    }
    adj.set_value(page_size + adj.value());
}

fn to_key_string(key: gdk::Key) -> String {
    key.name().map(|it| it.to_string()).unwrap_or_else(|| format!("{}", key.into_glib()))
}
