//! Conflicts, walk-ins, audited edits, search spellings, import and recents.

use std::path::{Path, PathBuf};

use super::*;
use crate::models::patient::{
    DeskPatient, DeskPatientUpdate, ImportPatientRow, ImportPatients, UpdatePatient,
};
use crate::services::audit_service;

const CNIC: &str = "35202-1234567-1";
const OTHER_CNIC: &str = "35202-7654321-3";

struct Db(PathBuf);

impl Drop for Db {
    fn drop(&mut self) {
        std::fs::remove_file(&self.0).ok();
    }
}

impl Db {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("bismi-reg-{}.db", uuid::Uuid::new_v4()));
        db::run_migrations(&path).expect("migrations");
        db::open(&path)
            .expect("open")
            .execute(
                "INSERT INTO users (id, username, display_name, password_hash, role) \
                 VALUES (1, 'tester', 'Desk', 'hash', 'reception')",
                [],
            )
            .expect("user");
        Self(path)
    }

    fn register(&self, input: DeskPatient) -> Result<Patient, AppError> {
        create_from_desk(&self.0, &actor(Role::Reception), input)
    }

    fn edit(&self, role: Role, id: i64, input: DeskPatientUpdate) -> Result<Patient, AppError> {
        update(&self.0, &actor(role), id, input)
    }

    fn events(&self) -> Vec<String> {
        let rows = audit_service::list(&self.0).expect("audit");
        rows.into_iter().map(|row| row.event_type).collect()
    }
}

fn actor(role: Role) -> SessionUser {
    SessionUser::test(role, None)
}

fn person(name: &str, cnic: Option<&str>, phone: Option<&str>) -> DeskPatient {
    DeskPatient {
        patient: CreatePatient {
            name: name.into(),
            phone: phone.map(Into::into),
            alt_phone: None,
            cnic: cnic.map(Into::into),
            cnic_reason: None,
            gender: Some("female".into()),
            date_of_birth: None,
            age_years: Some(30),
            address: None,
            blood_group: None,
            allergies: None,
            chronic_conditions: None,
            notes: None,
        },
        allow_shared_phone: false,
    }
}

fn unchanged(patient: &Patient) -> DeskPatientUpdate {
    DeskPatientUpdate {
        patient: UpdatePatient {
            name: patient.name.clone(),
            phone: patient.phone.clone(),
            alt_phone: None,
            cnic: patient.cnic.clone(),
            cnic_reason: patient.cnic_reason.clone(),
            gender: patient.gender.clone(),
            date_of_birth: None,
            age_years: patient.age_years,
            address: None,
            blood_group: None,
            allergies: None,
            chronic_conditions: None,
            notes: patient.notes.clone(),
        },
        allow_shared_phone: false,
        cnic_change_reason: None,
    }
}

fn found(path: &Path, query: &str) -> Vec<String> {
    let rows = search(path, query).expect("search");
    rows.into_iter().map(|patient| patient.name).collect()
}

#[test]
fn identifiers_are_stored_in_one_spelling_and_found_in_any() {
    let db = Db::new();
    let saved = db
        .register(person("Ayesha  Bibi", Some("3520212345671"), Some("+92 300 1234567")))
        .expect("saved");
    assert_eq!(saved.cnic.as_deref(), Some(CNIC));
    assert_eq!(saved.phone.as_deref(), Some("0300-1234567"));
    for query in [
        "3520212345671", CNIC, "35202-1234", "03001234567", "0300-1234567", "+923001234567",
        "bibi ayesha",
    ] {
        assert_eq!(found(&db.0, query), ["Ayesha Bibi"], "{query}");
    }
    assert!(found(&db.0, "Ayesha 3").is_empty(), "a digit in a name is not a phone search");
    assert!(found(&db.0, "%").is_empty());
}

#[test]
fn an_existing_cnic_is_blocked_and_names_the_record() {
    let db = Db::new();
    let first = db.register(person("Ayesha", Some(CNIC), None)).expect("first");
    let error = db.register(person("Someone", Some("3520212345671"), None)).expect_err("dup");
    assert_eq!(error.code(), "PATIENT_EXISTS");
    assert_eq!(error.patient_ids(), Some([first.id].as_slice()));
    let body = serde_json::to_value(&error).expect("json");
    assert_eq!(body["patientIds"][0], first.id);
}

#[test]
fn a_shared_phone_asks_first_then_flags_the_new_record() {
    let db = Db::new();
    let mother = db.register(person("Mother", Some(CNIC), Some("03001234567"))).expect("mother");
    let mut child = person("Child", Some(OTHER_CNIC), Some("0300-1234567"));
    let error = db.register(child.clone()).expect_err("must ask");
    assert_eq!(error.code(), "PHONE_IN_USE");
    assert!(error.to_string().contains("Mother"));
    child.allow_shared_phone = true;
    let saved = db.register(child).expect("different person");
    assert_ne!(saved.id, mother.id);
    let flag = format!("Shared phone with patient #{}", mother.id);
    assert_eq!(saved.notes.as_deref(), Some(flag.as_str()));
    // Neither record is stuck afterwards: an unrelated edit needs no answer.
    let mut edit = unchanged(&saved);
    edit.patient.address = Some("Kasur".into());
    db.edit(Role::Reception, saved.id, edit).expect("edit");
}

#[test]
fn cnic_and_phone_of_different_patients_is_a_hard_block() {
    let db = Db::new();
    let a = db.register(person("Phone Owner", Some(CNIC), Some("03001234567"))).expect("a");
    let b = db.register(person("Cnic Owner", Some(OTHER_CNIC), None)).expect("b");
    let mut input = person("Who", Some(OTHER_CNIC), Some("03001234567"));
    input.allow_shared_phone = true;
    let error = db.register(input).expect_err("hard block");
    assert_eq!(error.code(), "PATIENT_CONFLICT");
    assert_eq!(error.patient_ids(), Some([a.id, b.id].as_slice()));
    assert!(error.to_string().contains("This phone belongs to Phone Owner"));
    assert!(error.to_string().contains("this CNIC belongs to Cnic Owner"));
}

#[test]
fn walk_ins_need_a_reason_gender_and_age() {
    let db = Db::new();
    assert!(db.register(person("Unknown", None, None)).is_err());
    let mut walk_in = person("Unknown", None, None);
    walk_in.patient.cnic_reason = Some("Emergency, unconscious".into());
    let first = db.register(walk_in.clone()).expect("walk-in");
    let second = db.register(walk_in.clone()).expect("walk-ins never clash");
    assert_ne!(first.id, second.id);
    let mut no_gender = walk_in.clone();
    no_gender.patient.gender = None;
    assert!(db.register(no_gender).is_err());
    let mut no_age = walk_in.clone();
    no_age.patient.age_years = None;
    assert!(db.register(no_age.clone()).is_err());
    no_age.patient.date_of_birth = Some("2000-01-01".into());
    assert!(db.register(no_age).expect("dob").age_years.expect("derived age") >= 26);
    let mut landline = walk_in;
    landline.patient.phone = Some("042-35761999".into());
    assert!(db.register(landline).is_err());
}

#[test]
fn renames_and_cnic_changes_are_audited_and_cnic_is_admin_only() {
    let db = Db::new();
    let saved = db.register(person("Ayesha", Some(CNIC), None)).expect("saved");
    let mut rename = unchanged(&saved);
    rename.patient.name = "Ayesha Khan".into();
    db.edit(Role::Reception, saved.id, rename).expect("rename");
    assert!(db.events().contains(&"patient.rename".into()));

    let mut change = unchanged(&saved);
    change.patient.cnic = Some(OTHER_CNIC.into());
    change.cnic_change_reason = Some("Typed wrong at the desk".into());
    let error = db.edit(Role::Reception, saved.id, change.clone()).expect_err("desk");
    assert_eq!(error.code(), "FORBIDDEN");
    let mut removed = unchanged(&saved);
    removed.patient.cnic = None;
    removed.patient.cnic_reason = Some("lost".into());
    assert!(db.edit(Role::Reception, saved.id, removed).is_err());

    let mut silent = change.clone();
    silent.cnic_change_reason = Some("  ".into());
    assert!(db.edit(Role::Admin, saved.id, silent).is_err());
    let updated = db.edit(Role::Admin, saved.id, change).expect("admin");
    assert_eq!(updated.cnic.as_deref(), Some(OTHER_CNIC));
    assert!(db.events().contains(&"patient.cnic_change".into()));
}

#[test]
fn old_patients_without_cnic_stay_editable_and_can_gain_one() {
    let db = Db::new();
    db::open(&db.0)
        .expect("open")
        .execute_batch(
            "INSERT INTO patients (id, name, phone) VALUES (50, 'Old One', '042 3576 1999'); \
             INSERT INTO patients (id, name) VALUES (51, 'Old Two');",
        )
        .expect("legacy");
    let old = get(&db.0, 50).expect("viewable");
    let mut edit = unchanged(&old);
    edit.patient.address = Some("Lahore".into());
    db.edit(Role::Reception, 50, edit).expect("no false conflict, landline kept");
    let mut gains = unchanged(&get(&db.0, 51).expect("two"));
    gains.patient.cnic = Some(CNIC.into());
    db.edit(Role::Reception, 51, gains).expect("first CNIC");
    assert!(db.events().contains(&"patient.cnic_add".into()));
    let mut clash = unchanged(&old);
    clash.patient.cnic = Some(CNIC.into());
    assert_eq!(db.edit(Role::Admin, 50, clash).expect_err("taken").code(), "PATIENT_EXISTS");
}

#[test]
fn recents_follow_the_user_and_doctors_stay_scoped() {
    let db = Db::new();
    let first = db.register(person("First", Some(CNIC), None)).expect("first");
    let second = db.register(person("Second", Some(OTHER_CNIC), None)).expect("second");
    history_for(&db.0, first.id, &actor(Role::Reception)).expect("open page");
    let recent = recent_for(&db.0, &actor(Role::Reception), true).expect("recent");
    assert_eq!(recent.iter().map(|p| p.id).collect::<Vec<_>>(), [first.id, second.id]);
    let doctor = SessionUser::test(Role::Doctor, Some(9));
    // Doctors read every patient by default (clinical.doctors_see_all_patients).
    assert!(history_for(&db.0, first.id, &doctor).is_ok());
    doctors_own_patients_only(&db.0);
    assert!(recent_for(&db.0, &doctor, false).expect("doctor").is_empty());
    assert!(history_for(&db.0, first.id, &doctor).is_err());
}

fn doctors_own_patients_only(path: &Path) {
    crate::db::repositories::settings_repo::set(
        &db::open(path).expect("open"),
        "clinical.doctors_see_all_patients",
        "false",
    )
    .expect("setting");
}

fn row(line: i64, name: &str, cnic: &str, gender: &str, age: &str) -> ImportPatientRow {
    ImportPatientRow {
        line,
        name: name.into(),
        cnic: cnic.into(),
        phone: String::new(),
        gender: gender.into(),
        age: age.into(),
        address: String::new(),
        notes: String::new(),
    }
}

#[test]
fn import_previews_skips_duplicates_and_can_be_repeated() {
    let db = Db::new();
    db.register(person("Ayesha", Some(CNIC), None)).expect("existing");
    let rows = vec![
        row(2, "Ayesha Again", "3520212345671", "F", "30"),
        row(3, "Bilal", OTHER_CNIC, "male", "41"),
        row(4, "No Card", "", "f", "60"),
        row(5, "Bad Age", "", "f", "sixty"),
        row(6, "Bilal Twice", OTHER_CNIC, "m", "41"),
    ];
    let run = |dry_run| {
        let input = ImportPatients { rows: rows.clone(), dry_run };
        import(&db.0, &actor(Role::Admin), input).expect("import")
    };
    let preview = run(true);
    assert_eq!((preview.imported, preview.issues.len()), (2, 3));
    assert_eq!(list(&db.0).expect("list").len(), 1, "a preview stores nothing");
    let done = run(false);
    assert_eq!(done.imported, 2);
    let lines: Vec<i64> = done.issues.iter().map(|issue| issue.line).collect();
    assert_eq!(lines, [2, 5, 6]);
    let card = search(&db.0, "No Card").expect("search").remove(0);
    assert!(card.imported_at.is_some());
    assert_eq!(card.notes.as_deref(), Some("Imported from paper records"));
    assert_eq!(run(false).imported, 0, "the same file adds nobody twice");
}

#[test]
fn history_reads_every_visit_and_hides_money_from_clinical_roles() {
    let db = Db::new();
    let patient = db.register(person("Ayesha", Some(CNIC), None)).expect("patient");
    let doctor = crate::services::doctor_service::create(
        &db.0,
        crate::models::doctor::CreateDoctor {
            name: "Dr Ahmed".into(),
            specialty: None,
            default_fee_paise: 0,
            specialty_detail: None,
        },
    )
    .expect("doctor");
    let sql = format!(
        "INSERT INTO shifts (id, shift_type, business_date) VALUES (1, 'morning', '2026-12-01'); \
         INSERT INTO visits (id, shift_id, patient_id, patient_name, doctor_id) \
           VALUES (1, 1, {p}, 'Ayesha', {d}), (2, 1, {p}, 'Ayesha', NULL); \
         INSERT INTO visits (id, shift_id, patient_id, patient_name, status) \
           VALUES (3, 1, {p}, 'Ayesha', 'cancelled'); \
         INSERT INTO visit_charges (id, visit_id, category, description, amount_paise) VALUES \
           (1, 1, 'other', 'Fee', 50000), (2, 2, 'other', 'Dressing', 20000), \
           (3, 3, 'other', 'Cancelled', 90000); \
         INSERT INTO payments (charge_id, shift_id, amount_paise, method) VALUES (1, 1, 30000, 'cash');",
        p = patient.id,
        d = doctor.id
    );
    db::open(&db.0).expect("open").execute_batch(&sql).expect("seed");

    let full = history_for(&db.0, patient.id, &actor(Role::Reception)).expect("desk");
    assert_eq!(full.visits.len(), 3);
    let money = full.money.expect("money");
    assert_eq!(
        (money.billed_paise, money.paid_paise, money.outstanding_paise),
        (70_000, 30_000, 40_000)
    );
    assert_eq!(full.outstanding.expect("charges").len(), 2);
    assert_eq!(open_visit(&db.0, patient.id).expect("open").expect("visit").visit_id, 2);

    let own = SessionUser::test(Role::Doctor, Some(doctor.id));
    let everything = history_for(&db.0, patient.id, &own).expect("doctor");
    assert_eq!(everything.visits.len(), 3);
    doctors_own_patients_only(&db.0);
    let clinical = history_for(&db.0, patient.id, &own).expect("doctor");
    assert_eq!(clinical.visits.len(), 1);
    let body = serde_json::to_string(&clinical).expect("json");
    assert!(!body.contains("Paise") && !body.contains("invoice"), "{body}");
}
