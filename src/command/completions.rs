
use clap::{Command, Parser};
use clap_complete::{generate_to, Shell};

use crate::errors::AppResultU;



#[derive(Debug, Parser)]
pub struct Opt {
    /// Shell
    shell: Shell,
    /// Output to
    directory: String,
}


pub fn generate(opt: Opt, mut app: Command) -> AppResultU {
    generate_to(opt.shell, &mut app, env!("CARGO_PKG_NAME"), &opt.directory)?;
    Ok(())
}
