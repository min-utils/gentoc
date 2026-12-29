mod error;
mod parsers;
mod toc;

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    name = "gentoc",
    version,
    about = "Generate a Markdown Table of Contents from .md, .html, .htm, .docx, .epub, or .pdf files"
)]
struct Cli {
    /// Path to the input file
    file: PathBuf,

    /// Write output to file instead of stdout
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn run(cli: Cli) -> Result<(), error::GentocError> {
    let headings = parsers::extract_headings(&cli.file)?;

    if headings.is_empty() {
        eprintln!("No headings found in '{}'.", cli.file.display());
        return Ok(());
    }

    let body = toc::format_toc(&headings);
    let result = format!("## TABLE OF CONTENTS\n\n{body}\n");

    if let Some(out_path) = cli.output {
        fs::write(&out_path, result)?;
        println!("Table of contents written to '{}'", out_path.display());
    } else {
        print!("{result}");
    }

    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}
