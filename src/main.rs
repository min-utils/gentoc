mod error;
mod parsers;
mod toc;

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::Shell;

#[derive(Debug, Parser)]
#[command(
    name = "gentoc",
    version,
    about = "Generate a Markdown Table of Contents from document files",
    args_conflicts_with_subcommands = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Path to the input file
    file: Option<PathBuf>,

    /// Write output to file instead of stdout
    #[arg(short, long)]
    output: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Generate shell completion scripts
    Completions {
        /// Target shell (bash, elvish, fish, powershell, zsh)
        shell: Shell,
    },
}

fn run(cli: Cli) -> Result<(), error::GentocError> {
    if let Some(Commands::Completions { shell }) = cli.command {
        let mut cmd = Cli::command();
        clap_complete::generate(shell, &mut cmd, "gentoc", &mut std::io::stdout());
        return Ok(());
    }

    let Some(file) = cli.file else {
        Cli::command()
            .error(
                clap::error::ErrorKind::MissingRequiredArgument,
                "the following required argument was not provided: <FILE>",
            )
            .exit();
    };
    let headings = parsers::extract_headings(&file)?;

    if headings.is_empty() {
        eprintln!("No headings found in '{}'.", file.display());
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
