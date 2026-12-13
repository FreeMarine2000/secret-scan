use std::path::Path;
use std::process::{Child, Command, Stdio};
pub fn spawn_log(repo: &Path) -> anyhow::Result<Child> {
    let child = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "core.quotePath=false"])
        .args([
            "log",
            "-p",
            "--all",
            "-U0",
            "--no-color",
            "--no-ext-diff",
            "-M",
        ])
        .arg("--format=@@COMMIT@@%H%x1f%an%x1f%aI")
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;
    Ok(child)
}
