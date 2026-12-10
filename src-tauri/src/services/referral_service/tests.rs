use super::*;
use crate::db::repositories::lab_repo;
use crate::models::shift::OpenShift;
use crate::services::shift_service;

struct Fixture {
    path: std::path::PathBuf,
    vitd: i64,
    patient: i64,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_file(&self.path).ok();
    }
}

fn fixture() -> Fixture {
    let path = std::env::temp_dir().join(format!("bismi-referral-{}.db", uuid::Uuid::new_v4()));
    db::run_migrations(&path).expect("migrations");
    let shift = OpenShift { shift_type: "morning".into(), business_date: "2026-12-10".into(), opened_by: None, opening_cash_paise: 0 };
    shift_service::open(&path, shift).expect("shift");
    let conn = db::open(&path).expect("open");
    conn.execute(
        "INSERT INTO patients (name, cnic, phone) VALUES ('Ayesha Bibi', '35202-1234567-1', '0300-1112223')",
        [],
    )
    .expect("patient");
    let patient = conn.last_insert_rowid();
    let vitd = lab_repo::find_test_id_by_code(&conn, "VITD").expect("q").expect("seeded");
    Fixture { path, vitd, patient }
}

fn referral(f: &Fixture) -> CreateReferral {
    CreateReferral {
        visit_id: None,
        patient_id: Some(f.patient),
        patient: None,
        existing_patient_id: None,
        allow_shared_phone: false,
        test_ids: vec![f.vitd],
        sample_collected: true,
        notes: None,
    }
}

#[test]
fn referral_tests_are_hidden_from_desk_and_doctor_and_refused_on_their_orders() {
    let f = fixture();
    let has_vitd = |role| {
        lab_service::list_tests_for(&f.path, true, &SessionUser::test(role, None))
            .expect("tests")
            .iter()
            .any(|t| t.id == f.vitd)
    };
    assert!(!has_vitd(Role::Reception) && !has_vitd(Role::Doctor));
    assert!(has_vitd(Role::Lab) && has_vitd(Role::Admin));

    let lab = SessionUser::test(Role::Lab, None);
    let made = create(&f.path, &EventBus::new(), &lab, referral(&f)).expect("referral");
    let order = CreateLabOrder { visit_id: made.visit_id, test_ids: vec![f.vitd], profile_ids: vec![], notes: None };
    let error = lab_service::create_order(&f.path, order).expect_err("lab only");
    assert_eq!(error.code(), "LAB_ONLY_TEST");
}

#[test]
fn a_referral_books_a_charge_and_builds_the_whatsapp_link() {
    let f = fixture();
    let lab = SessionUser::test(Role::Lab, None);
    let made = create(&f.path, &EventBus::new(), &lab, referral(&f)).expect("referral");
    assert_eq!(made.test_names, vec!["Vitamin D (25-OH)".to_owned()]);
    assert!(!made.share.enabled, "no IDC number yet");
    let order = lab_service::get_order(&f.path, made.lab_order_id).expect("order");
    assert!(order.is_referral);
    let conn = db::open(&f.path).expect("open");
    let charged: i64 = conn
        .query_row("SELECT SUM(amount_paise) FROM visit_charges WHERE visit_id = ?1", [made.visit_id], |r| r.get(0))
        .expect("charge");
    assert_eq!(charged, 350_000);

    let settings = WhatsappSettings { enabled: true, idc_number: "0300 1234567".into(), idc_name: "IDC Rep".into() };
    save_whatsapp_settings(&f.path, settings, "admin").expect("settings");
    let share = share_for(&f.path, made.lab_order_id).expect("share");
    let url = share.url.expect("url");
    assert!(url.starts_with("https://wa.me/923001234567?text=New%20test%20referral"));
    for part in ["Patient: Ayesha Bibi", "CNIC: 35202-1234567-1", "Tests: Vitamin D (25-OH)", "Amount: Rs. 3,500",
        "Referred by: Walk-in", "Sample: already collected"] {
        assert!(share.message.contains(part), "{part} in {}", share.message);
    }

    mark_shared(&f.path, &lab, made.lab_order_id).expect("shared");
    let audited: i64 = conn
        .query_row("SELECT COUNT(*) FROM audit_log WHERE event_type = 'referral.shared'", [], |r| r.get(0))
        .expect("audit");
    assert_eq!(audited, 1);
}

#[test]
fn only_referral_tests_and_only_the_lab() {
    let f = fixture();
    let conn = db::open(&f.path).expect("open");
    let cbc = lab_repo::find_test_id_by_code(&conn, "HGB").expect("q").expect("hgb");
    let mut input = referral(&f);
    input.test_ids = vec![cbc];
    let lab = SessionUser::test(Role::Lab, None);
    assert_eq!(create(&f.path, &EventBus::new(), &lab, input).expect_err("ordinary").code(), "NOT_A_REFERRAL_TEST");
    let desk = SessionUser::test(Role::Reception, None);
    assert_eq!(create(&f.path, &EventBus::new(), &desk, referral(&f)).expect_err("desk").code(), "FORBIDDEN");
}
