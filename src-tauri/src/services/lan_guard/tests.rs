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
fn override_wins_then_detect_then_fail_closed() {
    let detected = || vec![Ipv4Addr::new(10, 0, 0, 5)];
    let pinned = parse_override(Some(" 192.168.1.10 "));
    assert_eq!(resolve(pinned, detected), SERVER.to_vec());
    assert_eq!(
        resolve(parse_override(Some("")), detected),
        vec![Ipv4Addr::new(10, 0, 0, 5)]
    );
    assert_eq!(resolve(parse_override(None), Vec::new), Vec::<Ipv4Addr>::new());
    assert!(resolve(parse_override(Some("8.8.8.8")), detected).is_empty());
    assert!(resolve(parse_override(Some("garbage")), detected).is_empty());
}

#[test]
fn only_private_ipv4_overrides_are_accepted() {
    assert!(validate_override("").is_ok());
    assert!(validate_override("192.168.0.20").is_ok());
    assert!(validate_override("172.20.1.1").is_ok());
    assert!(validate_override("8.8.8.8").is_err());
    assert!(validate_override("192.168.1").is_err());
    assert!(validate_override("::1").is_err());
}

#[test]
fn missing_stored_address_counts_as_local() {
    assert_eq!(parse_stored(None), loopback());
    assert_eq!(parse_stored(Some("garbage")), loopback());
    assert_eq!(parse_stored(Some("192.168.1.9")), ip("192.168.1.9"));
}
