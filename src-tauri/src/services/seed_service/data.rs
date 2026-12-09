//! Bismi Complex Hospital's real staff, doctors, wards and beds. Production
//! install data only: tests use their own `test_data_*` names.

/// Every seeded login starts with this password and must change it at first login.
pub const DEFAULT_PASSWORD: &str = "Bismi@2025";

pub struct DoctorSeed {
    pub name: &'static str,
    pub specialty: &'static str,
    pub fee_paise: i64,
    pub username: &'static str,
}

pub const DOCTORS: [DoctorSeed; 5] = [
    DoctorSeed { name: "Dr. Imad Aurangzeb", specialty: "Medical Officer", fee_paise: 50_000, username: "imad" },
    DoctorSeed { name: "Shoaib Aziz", specialty: "Medical Officer", fee_paise: 50_000, username: "shoaib" },
    DoctorSeed { name: "Azhar Husain Ch", specialty: "Medical Specialist", fee_paise: 100_000, username: "azhar" },
    DoctorSeed { name: "Sheza Tahir", specialty: "Peads Specialist", fee_paise: 100_000, username: "sheza" },
    DoctorSeed { name: "Ambreen", specialty: "Gynecologist", fee_paise: 150_000, username: "ambreen" },
];

pub struct WardSeed {
    pub name: &'static str,
    pub ward_type: &'static str,
    pub floor: &'static str,
    /// Bed numbers are `{prefix}-{nn}`: A-01, B-04, PR-01.
    pub bed_prefix: &'static str,
    pub beds: usize,
    pub daily_rate_paise: i64,
}

pub const WARDS: [WardSeed; 3] = [
    WardSeed { name: "Ward A", ward_type: "general", floor: "Ground", bed_prefix: "A", beds: 3, daily_rate_paise: 250_000 },
    WardSeed { name: "Ward B", ward_type: "general", floor: "Ground", bed_prefix: "B", beds: 4, daily_rate_paise: 250_000 },
    WardSeed { name: "Private Room", ward_type: "private", floor: "First", bed_prefix: "PR", beds: 1, daily_rate_paise: 600_000 },
];

pub struct StaffSeed {
    pub name: &'static str,
    /// `staff.role` (its CHECK list says `receptionist`, not `reception`).
    pub staff_role: &'static str,
    /// Login role code in `roles`.
    pub user_role: &'static str,
    /// Nurses are assigned to the first ward (Ward A).
    pub on_first_ward: bool,
    pub notes: Option<&'static str>,
    pub username: &'static str,
}

pub const STAFF: [StaffSeed; 5] = [
    StaffSeed { name: "Anusha", staff_role: "nurse", user_role: "nurse", on_first_ward: true, notes: Some("LVH / Nurse"), username: "anusha" },
    StaffSeed { name: "Sundas", staff_role: "nurse", user_role: "nurse", on_first_ward: true, notes: None, username: "sundas" },
    StaffSeed { name: "Shehzad", staff_role: "nurse", user_role: "nurse", on_first_ward: true, notes: None, username: "shehzad" },
    StaffSeed { name: "Hassan Raja", staff_role: "nurse", user_role: "nurse", on_first_ward: true, notes: Some("OT Technician"), username: "hassan.raja" },
    StaffSeed { name: "Hassan Tariq", staff_role: "receptionist", user_role: "reception", on_first_ward: false, notes: None, username: "hassan" },
];
