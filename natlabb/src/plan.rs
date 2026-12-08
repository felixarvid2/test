//! Översätter en topologi till de kommandon som bygger (och river) nätet.
//!
//! Kommandona är samma som i labbarna (`ip netns add`, `ip link add ... type
//! veth`, `ovs-vsctl add-port`, `ip link add ... type vxlan` ...), så att
//! användaren kan läsa dem och köra dem själv som ett skalskript.

use crate::model::Topology;

/// Ett kommando, som en argumentlista (ingen skalsyntax).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cmd {
    pub argv: Vec<String>,
    /// Fel ignoreras (används vid nedrivning och för `sysctl` som kanske saknas).
    pub ignore_error: bool,
}

/// En grupp kommandon med en rubrik, t.ex. "Namnrymder" eller "Kablar".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub title: String,
    pub cmds: Vec<Cmd>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, Default)]
pub struct PlanOptions {
    /// Användaren som ska äga TAP-gränssnitt i värdens namnrymd
    /// (`ip tuntap add ... user <uid>`), så att QEMU kan köras utan root.
    pub tap_owner_uid: Option<u32>,
}

impl Plan {
    pub fn cmds(&self) -> impl Iterator<Item = &Cmd> {
        self.steps.iter().flat_map(|s| s.cmds.iter())
    }
}

/// Kommandona som bygger hela topologin från noll.
pub fn build_plan(_t: &Topology, _opts: &PlanOptions) -> Plan {
    todo!()
}

/// Kommandona som river allt `build_plan` skapade. Alla har `ignore_error`.
pub fn teardown_plan(_t: &Topology) -> Plan {
    todo!()
}

/// Ett körbart bash-skript med en kommentar per steg.
pub fn to_shell_script(_plan: &Plan, _sudo: bool) -> String {
    todo!()
}

/// Ett kommando som en rad att visa eller kopiera, med citattecken där det behövs.
pub fn cmd_line(_argv: &[String]) -> String {
    todo!()
}

/// QEMU-kommandot som startar VM-noden `vm` med dess TAP-gränssnitt, eller
/// `None` om noden inte är en ansluten VM. Lägg till `ip netns exec <ns>`
/// först om TAP:en ligger i en namnrymd.
pub fn qemu_argv(_t: &Topology, _vm: crate::model::NodeId) -> Option<Vec<String>> {
    todo!()
}

/// Ett `<interface>`-block för libvirt som använder VM-nodens TAP.
pub fn libvirt_xml(_t: &Topology, _vm: crate::model::NodeId) -> Option<String> {
    todo!()
}
