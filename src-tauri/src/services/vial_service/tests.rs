use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::user::Role;
use crate::models::vial::{CollectVial, CreateDispatch, DispatchPayment, RecordCollection};
use crate::services::attendance_service;

fn setup() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-vial-test-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    let today = attendance_service::today();
    db::open(&path)
        .expect("open")
        .execute_batch(&format!(
            "INSERT INTO shifts (id, shift_type, business_date) VALUES (1, 'morning', '{today}');
             INSERT INTO visits (id, shift_id, patient_name, status) VALUES (1, 1, 'Amna Bibi', 'open');
             INSERT INTO users (id, username, display_name, password_hash, role) VALUES
               (2, 'lab1', 'Lab Tech', 'x', 'lab'), (3, 'desk', 'Desk', 'x', 'reception');
             INSERT INTO lab_tests (id, code, name) VALUES (901, 'T_CBC', 'Test CBC'), (902, 'T_HB', 'Test Hb'),
               (903, 'T_VITD', 'Test Vit D'), (904, 'T_NONE', 'Test Untubed');
             INSERT INTO lab_orders (id, visit_id, status, is_referral) VALUES (1, 1, 'ordered', 0), (2, 1, 'ordered', 1);
             INSERT INTO lab_order_items (id, lab_order_id, lab_test_id) VALUES
               (11, 1, 901), (12, 1, 902), (13, 1, 904), (21, 2, 903);"
        ))
        .expect("seed");
    path
}

fn lab() -> SessionUser {
    SessionUser::test_as(2, "lab1", "Lab Tech", Role::Lab, None)
}

fn desk() -> SessionUser {
    SessionUser::test_as(3, "desk", "Desk", Role::Reception, None)
}

fn type_id(path: &std::path::Path, code: &str) -> i64 {
    list_types(path, false).expect("types").into_iter().find(|kind| kind.code == code).expect(code).id
}

fn tube(vial_type_id: i64, volume_ml: f64) -> TestVial {
    TestVial { vial_type_id, vial_type_name: String::new(), cap_color: None, volume_ml, quantity: 1, notes: None }
}

#[test]
fn collection_groups_tubes_and_dispatch_books_cost_once() {
    let path = setup();
    let (edta, serum) = (type_id(&path, "EDTA"), type_id(&path, "SERUM"));
    set_test_vials(&path, &lab(), 901, vec![tube(edta, 3.0)]).expect("cbc tube");
    set_test_vials(&path, &lab(), 902, vec![tube(edta, 2.0)]).expect("hb tube");
    set_test_vials(&path, &lab(), 903, vec![tube(serum, 5.0)]).expect("vit d tube");
    assert!(set_test_vials(&path, &lab(), 903, vec![tube(serum, 5.0), tube(serum, 3.0)]).is_err(), "one row per type");

    let needs = collection::requirements(&path, 1).expect("requirements");
    assert_eq!(needs.required.len(), 2, "one EDTA for CBC+Hb, one serum for the referral");
    assert_eq!(needs.unconfigured_tests, vec!["Test Untubed".to_string()]);
    let edta_need = needs.required.iter().find(|need| !need.referral).expect("edta");
    assert_eq!((edta_need.volume_ml, edta_need.test_names.len()), (3.0, 2));

    let vial = |id, referral, code: &str| CollectVial { vial_type_id: id, referral, barcode: Some(code.into()), volume_ml: None };
    let input = RecordCollection { visit_id: 1, vials: vec![vial(edta, false, "b100"), vial(serum, true, "B200")] };
    let after = collection::record(&path, &desk(), input).expect("collect");
    assert!(after.required.iter().all(|need| need.collected == 1));
    assert_eq!(after.collected[0].barcode, "B100");
    assert_eq!(after.collected[0].lab_order_item_ids, vec![11, 12]);
    let again = RecordCollection { visit_id: 1, vials: vec![vial(edta, false, "B100")] };
    assert!(collection::record(&path, &desk(), again).is_err(), "barcodes are unique");
    let wrong = RecordCollection { visit_id: 1, vials: vec![vial(serum, false, "B300")] };
    assert!(collection::record(&path, &desk(), wrong).is_err(), "no plain test needs serum");

    let waiting = dispatch::awaiting(&path).expect("awaiting");
    assert_eq!(waiting.len(), 1);
    assert!(waiting[0].referral);
    let sent = dispatch::create(&path, &lab(), CreateDispatch { visit_vial_ids: vec![waiting[0].id], notes: None }).expect("dispatch");
    assert_eq!(sent.vials[0].patient_name.as_deref(), Some("Amna Bibi"));
    assert!(dispatch::create(&path, &lab(), CreateDispatch { visit_vial_ids: vec![waiting[0].id], notes: None }).is_err());

    crate::services::shift_service::open_for_test(&path, "desk");
    let paid = dispatch::pay(&path, &desk(), sent.id, DispatchPayment { cost_paise: 150_000, receipt_number: Some("R-1".into()) }).expect("pay");
    assert_eq!(paid.cost_paise, Some(150_000));
    assert!(dispatch::pay(&path, &desk(), sent.id, DispatchPayment { cost_paise: 1, receipt_number: None }).is_err());
    assert!(dispatch::finish(&path, &lab(), sent.id, "cancelled").is_err(), "a paid dispatch stays");
    let lab_view = dispatch::list(&path, &lab(), None).expect("list");
    assert_eq!(lab_view[0].cost_paise, None, "the lab never sees money");
    assert_eq!(lab_view[0].expected_cost_paise, None);
    assert!(lab_view[0].paid);
    let received = dispatch::finish(&path, &lab(), sent.id, "received").expect("received");
    assert_eq!(received.status, "received");
    std::fs::remove_file(path).ok();
}

#[test]
fn cancel_frees_tubes_and_reject_needs_a_reason() {
    let path = setup();
    let serum = type_id(&path, "SERUM");
    set_test_vials(&path, &lab(), 903, vec![tube(serum, 5.0)]).expect("tube");
    let vial = CollectVial { vial_type_id: serum, referral: true, barcode: Some("C100".into()), volume_ml: None };
    collection::record(&path, &lab(), RecordCollection { visit_id: 1, vials: vec![vial] }).expect("collect");
    let id = dispatch::awaiting(&path).expect("awaiting")[0].id;
    let sent = dispatch::create(&path, &lab(), CreateDispatch { visit_vial_ids: vec![id], notes: Some("rider".into()) }).expect("dispatch");
    dispatch::finish(&path, &lab(), sent.id, "cancelled").expect("cancel");
    assert_eq!(dispatch::awaiting(&path).expect("awaiting").len(), 1, "the tube can go again");
    assert!(collection::reject(&path, &lab(), id, " ").is_err());
    let rejected = collection::reject(&path, &lab(), id, "Haemolysed").expect("reject");
    assert_eq!(rejected.status, "rejected");
    assert_eq!(collection::requirements(&path, 1).expect("needs").required[0].collected, 0, "needs a redraw");
    std::fs::remove_file(path).ok();
}

#[test]
fn tube_types_validate_codes_and_colours() {
    let path = setup();
    let input = |code: &str, color: Option<&str>| SaveVialType {
        code: code.into(),
        name: "Test tube".into(),
        cap_color: color.map(Into::into),
        default_volume_ml: Some(2.0),
        common_uses: None,
        active: true,
        sort_order: 5,
    };
    assert!(save_type(&path, &lab(), None, input("edta", None)).is_err(), "code taken, case ignored");
    assert!(save_type(&path, &lab(), None, input("NEW", Some("red"))).is_err());
    let made = save_type(&path, &lab(), None, input("new", Some("#AA0000"))).expect("create");
    assert_eq!(made.code, "NEW");
    let renamed = save_type(&path, &lab(), Some(made.id), input("NEW2", None)).expect("update");
    assert_eq!(renamed.code, "NEW2");
    std::fs::remove_file(path).ok();
}
