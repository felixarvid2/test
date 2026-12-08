//! Hjälpprocessen som kör kommandon som root.
//!
//! Det grafiska programmet körs som vanlig användare och startar
//! `natlabb helper` en gång via `pkexec` (eller `sudo`, eller direkt om
//! programmet redan är root). Hjälpprocessen läser förfrågningar som JSON,
//! en per rad, på stdin och skriver svar, en per rad, på stdout.

use serde::{Deserialize, Serialize};

pub type JobId = u64;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "t")]
pub enum Request {
    /// Starta ett kommando. Utdatan strömmas rad för rad.
    Run { id: JobId, argv: Vec<String> },
    /// Skicka stdin till ett körande jobb (t.ex. ett skal i konsolen).
    Stdin { id: JobId, data: String },
    /// Avbryt ett körande jobb (SIGTERM till processgruppen, SIGKILL efter en sekund).
    Kill { id: JobId },
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "t")]
pub enum Response {
    /// Första raden: hjälpprocessen är redo och kör som `uid`.
    Hello { uid: u32, version: String },
    Line { id: JobId, stream: Stream, text: String },
    /// Jobbet är klart. `code` är `None` om det dödades av en signal.
    Exit { id: JobId, code: Option<i32> },
    /// Jobbet kunde inte startas (t.ex. programmet saknas).
    Error { id: JobId, message: String },
}

/// Huvudloopen för `natlabb helper`. Återvänder när stdin stängs; dödar då
/// alla jobb som fortfarande körs.
pub fn run_helper() -> anyhow::Result<()> {
    todo!()
}
