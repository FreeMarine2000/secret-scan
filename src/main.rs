mod model; mod source; mod parse;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
#[derive(Parser)]
#[command(version,about="Scan git repository and history for secrets")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}
#[derive(Subcommand)]
enum Cmd {
    Scan{
        #[arg(default_value = ".")]
        path: PathBuf
    },
}

fn main()->anyhow::Result<()> {
    let cli=Cli::parse();
    match cli.cmd{
        /// Scan every added line in a repo's history
        Cmd::Scan{path}=>{
            if !path.join(".git").exists(){
                anyhow::bail!("not a git repo: {}",path.display());
            }
            println!("Scanning {}",path.display())
        }
    }
   Ok(())
}
