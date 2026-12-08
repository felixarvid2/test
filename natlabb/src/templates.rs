//! Färdiga topologier som motsvarar labbarna.

use crate::model::Topology;

pub struct Template {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub build: fn() -> Topology,
}

pub fn all() -> Vec<Template> {
    todo!()
}
