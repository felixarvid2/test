//! Läser gränssnittens läge och räknare, så att ritytan kan visa länkar
//! som uppe/nere och blinka när trafik går.

use std::collections::HashMap;

/// (namnrymd eller `None` för värdens, gränssnittsnamn).
pub type IfKey = (Option<String>, String);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IfStatus {
    /// `UP`, `DOWN`, `LOWERLAYERDOWN`, `UNKNOWN` ...
    pub operstate: String,
    pub admin_up: bool,
    pub mtu: u32,
    pub mac: String,
    pub rx_packets: u64,
    pub tx_packets: u64,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

pub type StatusMap = HashMap<IfKey, IfStatus>;

/// Argumentlistan som läser alla gränssnitt i en namnrymd som JSON:
/// `ip -j -s link show` eller `ip -n <ns> -j -s link show`.
pub fn query_argv(_ns: Option<&str>) -> Vec<String> {
    todo!()
}

/// Tolkar utdatan från `query_argv` och lägger in den i `map`.
pub fn parse_into(_map: &mut StatusMap, _ns: Option<&str>, _json: &str) {
    todo!()
}
