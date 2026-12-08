//! Kontroller av en topologi innan den byggs.

use crate::model::{LinkId, NodeId, Topology};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Nätet går inte att bygga.
    Error,
    /// Det går att bygga, men troligen inte som du tänkt.
    Warning,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub severity: Severity,
    pub node: Option<NodeId>,
    pub link: Option<LinkId>,
    /// Meddelande på svenska.
    pub message: String,
}

/// Alla problem i topologin, fel först.
pub fn validate(_t: &Topology) -> Vec<Problem> {
    todo!()
}

pub fn has_errors(problems: &[Problem]) -> bool {
    problems.iter().any(|p| p.severity == Severity::Error)
}
