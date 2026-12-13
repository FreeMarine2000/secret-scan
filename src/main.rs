mod model;
mod parse;
mod source;
use clap::{Parser, Subcommand};
use std::io::{self, BufReader};
use std::path::PathBuf;
#[derive(Parser)]
#[command(version, about = "Scan git repository and history for secrets")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}
#[derive(Subcommand)]
enum Cmd {
    /// Scan every added line in a repo's history
    Scan {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Scan { path } => {
            if !path.join(".git").exists() {
                anyhow::bail!("not a git repo: {}", path.display());
            }
            let mut child = source::git::spawn_log(&path)?;
            let stdout = child.stdout.take().expect("stdout is piped");
            let mut reader = BufReader::new(stdout);
            io::copy(&mut reader, &mut io::stdout().lock())?;
            let status = child.wait()?;
            if !status.success() {
                anyhow::bail!("git log failed with status: {status}");
            }
        }
    }
    Ok(())
}
