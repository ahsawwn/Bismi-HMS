//! LAN restriction. A client is allowed when it is the machine itself
//! (loopback: the desktop app) or sits in the same /24 subnet as one of the
//! server's own LAN addresses. Everything else gets `LAN_ONLY`.

use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::errors::AppError;

/// Server addresses change with DHCP, so the lookup is cached briefly.
const CACHE_FOR: Duration = Duration::from_secs(30);

/// Connecting a UDP socket sends no packets; it only asks the OS which local
/// address would route to the target. Private targets cover LANs with no
/// internet gateway; the public one covers the usual default route.
const ROUTE_PROBES: [&str; 4] = [
    "8.8.8.8:80",
    "192.168.1.1:80",
    "10.0.0.1:80",
    "172.16.0.1:80",
];

static CACHE: Mutex<Option<(Instant, Vec<Ipv4Addr>)>> = Mutex::new(None);

pub fn loopback() -> IpAddr {
    IpAddr::V4(Ipv4Addr::LOCALHOST)
}

/// A stored address; sessions created before the column existed (or by the
/// desktop app) have none and count as local.
pub fn parse_stored(value: Option<&str>) -> IpAddr {
    value
        .and_then(|raw| raw.parse::<IpAddr>().ok())
        .unwrap_or_else(loopback)
}

pub fn is_on_same_lan(client_ip: IpAddr) -> bool {
    is_on_same_lan_with(client_ip, &server_lan_ips())
}

pub fn ensure_lan(client_ip: IpAddr) -> Result<(), AppError> {
    if is_on_same_lan(client_ip) {
        return Ok(());
    }
    Err(AppError::Domain {
        code: "LAN_ONLY",
        message: "This system can only be used from the hospital network.".into(),
    })
}

fn normalize(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6
            .to_ipv4_mapped()
            .map(IpAddr::V4)
            .unwrap_or(IpAddr::V6(v6)),
        v4 => v4,
    }
}

fn is_on_same_lan_with(client_ip: IpAddr, server_ips: &[Ipv4Addr]) -> bool {
    let client = normalize(client_ip);
    if client.is_loopback() {
        return true;
    }
    let IpAddr::V4(client) = client else {
        return false;
    };
    server_ips
        .iter()
        .any(|server| server.octets()[..3] == client.octets()[..3])
}

fn discover() -> Vec<Ipv4Addr> {
    let mut found = Vec::new();
    for target in ROUTE_PROBES {
        let local = UdpSocket::bind("0.0.0.0:0")
            .and_then(|socket| socket.connect(target).map(|_| socket))
            .and_then(|socket| socket.local_addr());
        if let Ok(address) = local {
            if let IpAddr::V4(ip) = address.ip() {
                if !ip.is_unspecified() && !ip.is_loopback() && !found.contains(&ip) {
                    found.push(ip);
                }
            }
        }
    }
    found
}

fn server_lan_ips() -> Vec<Ipv4Addr> {
    let Ok(mut cache) = CACHE.lock() else {
        return discover();
    };
    if let Some((at, ips)) = cache.as_ref() {
        if at.elapsed() < CACHE_FOR {
            return ips.clone();
        }
    }
    let ips = discover();
    *cache = Some((Instant::now(), ips.clone()));
    ips
}

#[cfg(test)]
mod tests {
    use super::*;

    const SERVER: [Ipv4Addr; 1] = [Ipv4Addr::new(192, 168, 1, 10)];

    fn ip(raw: &str) -> IpAddr {
        raw.parse().expect("ip")
    }

    #[test]
    fn same_slash_24_is_allowed() {
        assert!(is_on_same_lan_with(ip("192.168.1.55"), &SERVER));
        assert!(is_on_same_lan_with(ip("::ffff:192.168.1.200"), &SERVER));
    }

    #[test]
    fn other_subnets_and_public_addresses_are_refused() {
        assert!(!is_on_same_lan_with(ip("192.168.2.55"), &SERVER));
        assert!(!is_on_same_lan_with(ip("8.8.8.8"), &SERVER));
        assert!(!is_on_same_lan_with(ip("fe80::1"), &SERVER));
    }

    #[test]
    fn loopback_is_always_allowed_even_without_a_lan() {
        assert!(is_on_same_lan_with(ip("127.0.0.1"), &[]));
        assert!(is_on_same_lan_with(ip("::1"), &[]));
        assert!(!is_on_same_lan_with(ip("192.168.1.55"), &[]));
    }

    #[test]
    fn missing_stored_address_counts_as_local() {
        assert_eq!(parse_stored(None), loopback());
        assert_eq!(parse_stored(Some("garbage")), loopback());
        assert_eq!(parse_stored(Some("192.168.1.9")), ip("192.168.1.9"));
    }
}
