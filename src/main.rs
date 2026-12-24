mod keychron;
mod keymap;
mod qmk;
mod stroke;
mod via;

use clap::{Parser, Subcommand};
use keymap::{apply_options, format_keymap, parse_keymap, parse_keymap_doc, KeymapDoc};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "kbd_sync", about = "Bidirectional IntelliJ & QMK keymap tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print a human-readable summary table of an IntelliJ keymap XML
    Summary {
        file: PathBuf,
        #[arg(long)]
        hide_unbound: bool,
        #[arg(long)]
        sort_by_key: bool,
    },
    /// Convert an IntelliJ keymap XML into editable TOML
    ToToml {
        file: PathBuf,
    },
    /// Convert an edited TOML keymap back into IntelliJ XML
    ToXml {
        file: PathBuf,
    },
    /// Render a physical keyboard grid from a C979 or Q13 Ultra JSON file
    Grid {
        file: PathBuf,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Summary { file, hide_unbound, sort_by_key } => {
            let xml = fs::read_to_string(&file)?;
            let bindings = apply_options(parse_keymap(&xml)?, hide_unbound, sort_by_key);
            println!("{}", format_keymap(&bindings));
        }
        Commands::ToToml { file } => {
            let xml = fs::read_to_string(&file)?;
            let doc = parse_keymap_doc(&xml)?;
            print!("{}", doc.to_toml()?);
        }
        Commands::ToXml { file } => {
            let toml_text = fs::read_to_string(&file)?;
            let doc = KeymapDoc::from_toml(&toml_text)?;
            println!("{}", doc.to_xml()?);
        }
        Commands::Grid { file } => {
            let json = fs::read_to_string(&file)?;
            if let Ok(q13) = keychron::parse_keychron_layout(&json) {
                println!("{}", keychron::format_all_q13_grids(&q13));
            } else {
                let c979 = via::parse_via_layout(&json)?;
                println!("{}", via::format_all_grids(&c979, 16));
            }
        }
    }

    Ok(())
}
