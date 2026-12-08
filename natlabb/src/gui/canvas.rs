//! Ritytan: enheter, kablar, verktyg, panorering och zoom.

use std::collections::HashMap;

use eframe::egui::{self, Vec2};

use crate::model::{LinkId, NodeId, NodeKind, Topology};
use crate::status::StatusMap;
use crate::validate::Problem;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// Markera, flytta, högerklicka.
    Select,
    /// Klicka på ritytan för att placera en enhet av den här sorten.
    Place(NodeKind),
    /// Klicka på en enhet och sedan på en annan för att dra en kabel.
    Cable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Selection {
    #[default]
    None,
    Node(NodeId),
    Link(LinkId),
}

/// Ritytans eget tillstånd.
pub struct CanvasState {
    pub offset: Vec2,
    pub zoom: f32,
    pub tool: Tool,
    pub selection: Selection,
    /// Första enheten när en kabel dras.
    pub cable_from: Option<NodeId>,
    /// Visa gränssnittsnamn och adresser vid kablarnas ändar.
    pub show_labels: bool,
}

impl Default for CanvasState {
    fn default() -> Self {
        CanvasState {
            offset: Vec2::ZERO,
            zoom: 1.0,
            tool: Tool::Select,
            selection: Selection::None,
            cable_from: None,
            show_labels: true,
        }
    }
}

/// Det som byggts på riktigt, för att visa läget i ritytan.
pub struct LiveView<'a> {
    /// Har topologin byggts (och inte rivits)?
    pub applied: bool,
    pub status: &'a StatusMap,
    /// Trafik per länk, 0.0–1.0, som tonar ut. Ritas som ett sken längs kabeln.
    pub activity: &'a HashMap<LinkId, f32>,
    pub problems: &'a [Problem],
}

/// Saker ritytan ber appen göra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanvasAction {
    /// Topologin ändrades (flytt avslutad, enhet/kabel tillagd eller borttagen).
    /// Appen sparar ett ångra-steg.
    Changed,
    /// Öppna konsolen för en enhet (dubbelklick eller högerklick).
    OpenConsole(NodeId),
    /// Öppna ett riktigt terminalfönster i enhetens namnrymd.
    OpenTerminal(NodeId),
    /// Fånga trafik på kabeln, på den här enhetens ände.
    Capture { link: LinkId, at: NodeId },
    /// Starta VM:en med QEMU.
    StartVm(NodeId),
    /// Visa ping-dialogen med enheten som källa.
    Ping(NodeId),
}

/// Ritar och hanterar ritytan. Fyller hela `ui`.
pub fn show(
    _ui: &mut egui::Ui,
    _topo: &mut Topology,
    _state: &mut CanvasState,
    _live: &LiveView<'_>,
) -> Vec<CanvasAction> {
    todo!()
}

/// Ritar en enhetsikon (används också i verktygspaletten). `rect` är ikonens yta.
pub fn paint_icon(_painter: &egui::Painter, _rect: egui::Rect, _kind: NodeKind, _color: egui::Color32) {
    todo!()
}

/// Zoomar och panorerar så att alla enheter syns i `view` (ritytans yta på skärmen).
pub fn zoom_to_fit(_state: &mut CanvasState, _topo: &Topology, _view: egui::Rect) {
    todo!()
}
