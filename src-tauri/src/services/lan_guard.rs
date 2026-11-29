//! LAN restriction. A client is allowed when it is the machine itself
//! (loopback: the desktop app) or sits in the same /24 subnet as the server's
//! LAN address. That address is `settings.lan_override_ip` when set, else
//! auto-detected; with neither (or a bad override) only loopback gets in.
//! Everything else gets `LAN_ONLY`.

use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::db::{self, repositories::settings_repo};
use crate::errors::AppError;
use crate::models::settings::LanInfo;

pub const OVERRIDE_KEY: &str = "lan_override_ip";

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

/// Set once at boot so the guard can read the override without every caller
/// passing a database path. Unset (tests, mobile) means auto-detect only.
static DB_PATH: OnceLock<PathBuf> = OnceLock::new();

pub fn init(db_path: &Path) {
    let _ = DB_PATH.set(db_path.to_path_buf());
    invalidate();
}

/// Drops the cached address so a saved override applies to the next request.
pub fn invalidate() {
    if let Ok(mut cache) = CACHE.lock() {
        *cache = None;
    }
}

/// What the override setting resolves to.
#[derive(Debug, PartialEq, Eq)]
enum Override {
    Unset,
    Valid(Ipv4Addr),
    Invalid,
}

fn parse_override(raw: Option<&str>) -> Override {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        None => Override::Unset,
        Some(value) => match value.parse::<Ipv4Addr>() {
            Ok(ip) if ip.is_private() => Override::Valid(ip),
            _ => Override::Invalid,
        },
    }
}

/// Only a private IPv4 address (10/8, 172.16/12, 192.168/16) may be set; a
/// public one would open its whole /24 to the API. Blank clears it.
pub fn validate_override(value: &str) -> Result<(), AppError> {
    match parse_override(Some(value)) {
        Override::Invalid => Err(AppError::Validation(
            "LAN override must be a private IPv4 address such as 192.168.1.10, or blank".into(),
        )),
        _ => Ok(()),
    }
}

fn read_override(db_path: &Path) -> Override {
    let stored = db::open(db_path)
        .and_then(|connection| settings_repo::get(&connection, OVERRIDE_KEY));
    match stored {
        Ok(value) => parse_override(value.as_deref()),
        // An unreadable setting must not silently widen access.
        Err(_) => Override::Invalid,
    }
}

/// Override first, then auto-detect, then nothing (fail closed: loopback only).
fn resolve(override_ip: Override, detect: impl FnOnce() -> Vec<Ipv4Addr>) -> Vec<Ipv4Addr> {
    match override_ip {
        Override::Valid(ip) => vec![ip],
        Override::Invalid => Vec::new(),
        Override::Unset => detect(),
    }
}

/// This device's own private LAN address, from the same route probe the guard
/// uses. Needs no database, so the Android client (no `AppState`) can call it
/// to show staff which subnet the hospital server should be on.
pub fn device_ip() -> Option<String> {
    discover()
        .into_iter()
        .find(|ip| ip.is_private())
        .map(|ip| ip.to_string())
}

/// Settings → Server & LAN: what was detected, what is stored, and what the
/// guard actually uses.
pub fn lan_info(db_path: &Path) -> Result<LanInfo, AppError> {
    let connection = db::open(db_path)?;
    let stored = settings_repo::get(&connection, OVERRIDE_KEY)?.unwrap_or_default();
    let detected = discover();
    let effective = resolve(parse_override(Some(&stored)), || detected.clone());
    Ok(LanInfo {
        detected_ips: detected.iter().map(ToString::to_string).collect(),
        override_ip: stored.trim().to_owned(),
        effective_ip: effective.first().map(ToString::to_string),
    })
}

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

fn current_ips() -> Vec<Ipv4Addr> {
    let override_ip = DB_PATH
        .get()
        .map(|path| read_override(path))
        .unwrap_or(Override::Unset);
    resolve(override_ip, discover)
}

/// The server's LAN address(es), cached for `CACHE_FOR`.
fn server_lan_ips() -> Vec<Ipv4Addr> {
    let Ok(mut cache) = CACHE.lock() else {
        return current_ips();
    };
    if let Some((at, ips)) = cache.as_ref() {
        if at.elapsed() < CACHE_FOR {
            return ips.clone();
        }
    }
    let ips = current_ips();
    *cache = Some((Instant::now(), ips.clone()));
    ips
}

#[cfg(test)]
mod tests;
