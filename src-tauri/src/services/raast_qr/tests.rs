use std::collections::BTreeMap;

use super::*;

fn bismi() -> RaastMerchant {
    RaastMerchant {
        id: "PK36SCBL0000001123456702".into(),
        name: "BISMI COMPLEX HOSPITAL".into(),
        city: "KARACHI".into(),
        mcc: "8062".into(),
    }
}

/// Independent reader: fails on a wrong length prefix or leftover bytes.
fn parse(mut text: &str) -> BTreeMap<String, String> {
    let mut tags = BTreeMap::new();
    while !text.is_empty() {
        let length: usize = text[2..4].parse().expect("length");
        tags.insert(text[..2].to_owned(), text[4..4 + length].to_owned());
        text = &text[4 + length..];
    }
    tags
}

/// Bit-by-bit long division, written differently from `crc16_ccitt`.
fn reference_crc(text: &str) -> u16 {
    let mut register: u32 = 0xFFFF;
    for byte in text.bytes() {
        for bit in (0..8).rev() {
            let out = (register >> 15) & 1;
            register = (register << 1) & 0xFFFF;
            if out ^ (u32::from(byte >> bit) & 1) == 1 {
                register ^= 0x1021;
            }
        }
    }
    register as u16
}

#[test]
fn crc_matches_the_published_check_value() {
    assert_eq!(crc16_ccitt(b"123456789"), 0x29B1);
    assert_eq!(reference_crc("123456789"), 0x29B1);
}

#[test]
fn payload_decodes_to_the_expected_tags_and_checksum() {
    let payload = generate_raast_payload(&bismi(), 150_000, "BCH-20261202-0007").expect("payload");
    println!("{payload}");
    let tags = parse(&payload);
    assert_eq!(tags["00"], "01");
    assert_eq!(tags["01"], "12");
    let account = parse(&tags["27"]);
    assert_eq!(account["00"], "PK.COM.RAAST");
    assert_eq!(account["02"], "PK36SCBL0000001123456702");
    assert!(!account.contains_key("01"), "bank BIN is left to the bank");
    assert_eq!(tags["52"], "8062");
    assert_eq!(tags["53"], "586");
    assert_eq!(tags["54"], "1500.00");
    assert_eq!(tags["58"], "PK");
    assert_eq!(tags["59"], "BISMI COMPLEX HOSPITAL");
    assert_eq!(tags["60"], "KARACHI");
    assert_eq!(parse(&tags["62"])["05"], "BCH-20261202-0007");
    let (body, crc) = payload.split_at(payload.len() - 4);
    assert!(body.ends_with("6304"));
    assert_eq!(crc, format!("{:04X}", reference_crc(body)));
}

#[test]
fn amounts_keep_paisa_and_long_text_is_cut() {
    let merchant = RaastMerchant {
        name: "BISMI COMPLEX HOSPITAL AND MATERNITY HOME".into(),
        city: "RAHIM YAR KHAN CITY".into(),
        ..bismi()
    };
    let payload =
        generate_raast_payload(&merchant, 105, "حوالہ VISIT-123456789-CHARGE-123456789").expect("ok");
    let tags = parse(&payload);
    assert_eq!(tags["54"], "1.05");
    assert_eq!(tags["59"].len(), 25);
    assert!(tags["60"].len() <= 15);
    assert!(parse(&tags["62"])["05"].len() <= 25);
    assert!(payload.is_ascii());
}

#[test]
fn an_unconfigured_merchant_still_gives_a_well_formed_test_payload() {
    let merchant = RaastMerchant {
        mcc: "8062".into(),
        ..RaastMerchant::default()
    };
    let tags = parse(&generate_raast_payload(&merchant, 100, "TEST").expect("payload"));
    assert!(!parse(&tags["27"]).contains_key("02"));
    assert!(!tags.contains_key("59"));
    for amount in [0, -100] {
        assert!(generate_raast_payload(&bismi(), amount, "X").is_err());
    }
}

#[test]
fn qr_is_a_png_data_url_of_the_right_size() {
    let payload = generate_raast_payload(&bismi(), 150_000, "BCH-1").expect("payload");
    let url = generate_raast_qr(&payload).expect("qr");
    let encoded = url.strip_prefix("data:image/png;base64,").expect("prefix");
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .expect("base64");
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .expect("png");
    let mut pixels = vec![0; reader.output_buffer_size().expect("size")];
    let info = reader.next_frame(&mut pixels).expect("frame");
    let modules = QrCode::new(&payload).expect("code").width();
    assert_eq!(info.width as usize, (modules + 8) * MODULE_PX);
    assert_eq!(info.width, info.height);
    // Border is blank; the first finder-pattern module is dark.
    assert_eq!(pixels[0], 255);
    let corner = QUIET_MODULES * MODULE_PX;
    assert_eq!(pixels[corner * info.width as usize + corner], 0);
}
