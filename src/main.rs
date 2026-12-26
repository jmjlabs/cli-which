use std::env;
use std::process::ExitCode;

use clap::Parser;
use cli_which::resolve_in_path;

#[derive(Parser, Debug)]
#[command(
    name = "cli-which",
    version,
    about = "Locate executable commands in PATH"
)]
struct Cli {
    /// Print all matching pathnames for each argument
    #[arg(short = 'a', long = "all")]
    all: bool,

    /// Suppress output; return exit status only
    #[arg(short = 's', long = "silent")]
    silent: bool,

    /// Command names to resolve
    #[arg(required = true)]
    commands: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let path_env = env::var("PATH").unwrap_or_default();
    let mut all_found = true;

    for cmd in &cli.commands {
        let hits = resolve_in_path(cmd, &path_env, cli.all);
        if hits.is_empty() {
            all_found = false;
        } else if !cli.silent {
            for p in hits {
                println!("{}", p.display());
            }
        }
    }

    if all_found {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
