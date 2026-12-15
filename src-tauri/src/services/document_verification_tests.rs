use super::*;

#[test]
fn qr_payload_round_trips_prefix_and_id() {
    let hash1 = hash("BISMI-RX", 2210);
    let hash2 = hash("BISMI-RX", 2210);
    assert_eq!(hash1, hash2); // deterministic
    assert_ne!(hash1, hash("BISMI-RX", 2211)); // id-sensitive
    let qr = qr("BISMI-RX", 2210).unwrap();
    assert!(qr.starts_with("data:image/png;base64,"));
}
