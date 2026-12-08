use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "natlabb", version, about = "Bygg riktiga virtuella nät i Linux")]
struct Cli {
    #[command(subcommand)]
    cmd: Option<Command>,
    /// Topologi att öppna i det grafiska programmet.
    file: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Visa skalskriptet som bygger topologin.
    Script {
        file: PathBuf,
        /// Skriv nedrivningen i stället.
        #[arg(long)]
        teardown: bool,
        /// Sätt `sudo` före varje kommando.
        #[arg(long)]
        sudo: bool,
    },
    /// Kontrollera topologin.
    Check { file: PathBuf },
    /// Bygg topologin på riktigt (kräver root).
    Apply { file: PathBuf },
    /// Riv topologin (kräver root).
    Teardown { file: PathBuf },
    /// Spara en av mallarna som fil (utan namn: lista mallarna).
    Template { id: Option<String>, out: Option<PathBuf> },
    /// Intern: hjälpprocessen som kör kommandon som root.
    #[command(hide = true)]
    Helper,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Some(c) => natlabb_cli::run(c),
        None => run_gui(cli.file),
    }
}

#[cfg(feature = "gui")]
fn run_gui(file: Option<PathBuf>) -> anyhow::Result<()> {
    natlabb::gui::run(file)
}

#[cfg(not(feature = "gui"))]
fn run_gui(_file: Option<PathBuf>) -> anyhow::Result<()> {
    anyhow::bail!("byggt utan grafiskt gränssnitt; se `natlabb --help`")
}

mod natlabb_cli {
    use super::Command;

    pub fn run(_c: Command) -> anyhow::Result<()> {
        todo!()
    }
}
