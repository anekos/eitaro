
use std::path::Path;

use clap::Parser;

use crate::dictionary::Dictionary;
use crate::errors::AppResultU;



#[derive(Debug, Parser)]
pub struct Opt {
    /// Level
    word: String,
}


pub fn level<T: AsRef<Path>>(opt: Opt, dictionary_path: &T) -> AppResultU {
    let mut dic = Dictionary::new(dictionary_path);
    if let Some(found) = dic.get_level(&opt.word)? {
        println!("{}", found);
    } else {
        eprintln!("Not available");
    }
    Ok(())
}
