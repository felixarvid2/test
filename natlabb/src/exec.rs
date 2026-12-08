//! Kör kommandon via hjälpprocessen, från det grafiska programmet och
//! kommandoraden.

use crate::helper::{JobId, Stream};
use crate::plan::Plan;

/// Hur hjälpprocessen startas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Backend {
    /// Programmet är redan root: starta hjälpprocessen direkt.
    Direct,
    /// `sudo <exe> helper` (lösenord via `SUDO_ASKPASS` om det finns, annars `sudo -n`).
    Sudo,
    /// `pkexec <exe> helper`: ett grafiskt lösenordsfönster.
    Pkexec,
    /// Kör ingenting; låtsas att allt lyckas. För att öva och för tester.
    DryRun,
}

impl Backend {
    /// Bästa valet för den här processen: `Direct` om euid är 0, annars
    /// `Pkexec` om `pkexec` finns, annars `Sudo`.
    pub fn detect() -> Backend {
        todo!()
    }

    pub fn label(self) -> &'static str {
        match self {
            Backend::Direct => "root",
            Backend::Sudo => "sudo",
            Backend::Pkexec => "pkexec",
            Backend::DryRun => "torrkörning",
        }
    }
}

/// Händelser från körningen, hämtas med `Executor::poll`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Line { job: JobId, stream: Stream, text: String },
    Exit { job: JobId, code: Option<i32> },
    Error { job: JobId, message: String },
    /// En plan har börjat köra kommando nummer `index` av `total`.
    PlanCmd { plan: JobId, index: usize, total: usize, line: String },
    /// Ett kommando i en plan är klart.
    PlanCmdDone { plan: JobId, index: usize, code: Option<i32>, output: String, ignored: bool },
    /// Hela planen är klar. `ok` är falskt om ett kommando utan
    /// `ignore_error` misslyckades (planen stannar då där).
    PlanDone { plan: JobId, ok: bool },
    /// Hjälpprocessen har dött eller gick inte att starta.
    HelperDown { message: String },
}

/// Resultatet av `run_blocking`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Output {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Output {
    pub fn ok(&self) -> bool {
        self.code == Some(0)
    }
}

/// En anslutning till hjälpprocessen. Billig att klona (delar anslutning).
#[derive(Clone)]
pub struct Executor {
    // Implementationen väljer fälten.
}

impl Executor {
    /// Startar hjälpprocessen och väntar på `Hello` (högst 60 s, så att
    /// användaren hinner skriva lösenordet).
    pub fn start(_backend: Backend) -> anyhow::Result<Executor> {
        todo!()
    }

    pub fn backend(&self) -> Backend {
        todo!()
    }

    /// Lever hjälpprocessen?
    pub fn alive(&self) -> bool {
        todo!()
    }

    /// Startar ett kommando som strömmar utdata (ping, tcpdump ...).
    pub fn spawn(&self, _argv: Vec<String>) -> JobId {
        todo!()
    }

    pub fn write_stdin(&self, _job: JobId, _data: &str) {
        todo!()
    }

    pub fn kill(&self, _job: JobId) {
        todo!()
    }

    /// Kör ett kommando och väntar på att det blir klart. Händelserna för
    /// jobbet hamnar inte i `poll`.
    pub fn run_blocking(&self, _argv: Vec<String>, _timeout: std::time::Duration) -> Output {
        todo!()
    }

    /// Kör en plan kommando för kommando i en egen tråd. Framstegen kommer
    /// som `PlanCmd`/`PlanCmdDone`/`PlanDone` i `poll`.
    pub fn run_plan(&self, _plan: Plan) -> JobId {
        todo!()
    }

    /// Alla händelser sedan förra anropet. Blockerar inte.
    pub fn poll(&self) -> Vec<Event> {
        todo!()
    }
}
