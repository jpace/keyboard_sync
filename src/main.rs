mod keymap;
mod stroke;
mod via;
mod qmk;
mod keychron;

use clap::Parser;
use keymap::{
    format_keymap,
    parse_keymap,
    apply_options
};
use std::fs;
use std::path::PathBuf;
use crate::keymap::format_grouped;

#[derive(Parser)]
#[command(name = "kbd_sync", about = "Parse and format IntelliJ keymap XML files")]
struct Cli {
    /// Path to the IntelliJ keymap XML file
    #[arg(default_value = "intellij-jpace-c979.xml")]
    file: PathBuf,

    /// Hide actions that have no shortcuts bound
    #[arg(long)]
    hide_unbound: bool,

    /// Sort output by keystroke instead of action ID
    #[arg(long)]
    sort_by_key: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let xml = fs::read_to_string(&cli.file)?;
    let bindings = parse_keymap(&xml)?;
    let bindings = apply_options(bindings, cli.hide_unbound, cli.sort_by_key);

    println!("{}", format_grouped(&bindings));
    Ok(())
}
