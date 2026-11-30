use std::net::IpAddr;

use sc_netcheck::probe::vpn_like;

pub fn interfaces() -> Vec<String> {
    let found = match if_addrs::get_if_addrs() {
        Ok(found) => found,
        Err(error) => {
            tracing::debug!(%error, "network interfaces unreadable");
            return Vec::new();
        }
    };
    let mut names: Vec<String> = found
        .into_iter()
        .filter(|iface| !matches!(iface.oper_status, if_addrs::IfOperStatus::Down))
        .filter(|iface| routable(iface.ip()))
        .map(|iface| iface.name)
        .filter(|name| vpn_like(name))
        .collect();
    names.sort();
    names.dedup();
    names
}

fn routable(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => !v4.is_loopback() && !v4.is_link_local(),
        IpAddr::V6(v6) => !v6.is_loopback() && (v6.segments()[0] & 0xFFC0) != 0xFE80,
    }
}
