use std::net::Ipv4Addr;

use crate::model::AdapterKind;

/// An adapter as shown to the user, disabled ones included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interface {
    pub name: String,
    pub kind: AdapterKind,
    pub enabled: bool,
    pub connected: bool,
    pub ipv4: Option<Ipv4Addr>,
    pub mac: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkTarget {
    Lan,
    Wifi,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("this computer has no adapter of that type")]
pub struct NoSuchAdapter;

/// The adapters to enable or disable, enabling first so the machine stays online.
pub fn switch_plan(
    interfaces: &[Interface],
    target: NetworkTarget,
) -> Result<Vec<(String, bool)>, NoSuchAdapter> {
    let (on, off) = match target {
        NetworkTarget::Lan => (AdapterKind::Wired, AdapterKind::Wireless),
        NetworkTarget::Wifi => (AdapterKind::Wireless, AdapterKind::Wired),
        NetworkTarget::Both => {
            return Ok(interfaces
                .iter()
                .map(|interface| (interface.name.clone(), true))
                .collect());
        }
    };

    let of_kind = |kind: AdapterKind, enable: bool| {
        interfaces
            .iter()
            .filter(move |interface| interface.kind == kind)
            .map(move |interface| (interface.name.clone(), enable))
    };

    let mut plan: Vec<(String, bool)> = of_kind(on, true).collect();

    if plan.is_empty() {
        return Err(NoSuchAdapter);
    }

    plan.extend(of_kind(off, false));

    Ok(plan)
}
