use serde::{Deserialize, Serialize};

/// Fixed behavioral profile. A role's permissions can be edited, but its
/// profile cannot: it is what enforces doctor scoping and clinical redaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RoleProfile {
    Admin,
    Reception,
    Doctor,
    Lab,
    Pharmacy,
    Accountant,
    Nurse,
    /// Phone-only: staff tasks, notifications, attendance. No clinical data, no money.
    Cleaner,
}

impl RoleProfile {
    pub const ALL: [Self; 8] = [
        Self::Admin,
        Self::Reception,
        Self::Doctor,
        Self::Lab,
        Self::Pharmacy,
        Self::Accountant,
        Self::Nurse,
        Self::Cleaner,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Reception => "reception",
            Self::Doctor => "doctor",
            Self::Lab => "lab",
            Self::Pharmacy => "pharmacy",
            Self::Accountant => "accountant",
            Self::Nurse => "nurse",
            Self::Cleaner => "cleaner",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Admin => "Administrator",
            Self::Reception => "Front desk",
            Self::Doctor => "Doctor",
            Self::Lab => "Laboratory",
            Self::Pharmacy => "Pharmacy",
            Self::Accountant => "Accounts",
            Self::Nurse => "Nursing (ward)",
            Self::Cleaner => "Cleaning / housekeeping",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|profile| profile.as_str() == value)
    }
}

/// A command-family permission stored in `role_permissions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Authenticated,
    Admin,
    Desk,
    Finance,
    ClinicalRead,
    Prescriber,
    Lab,
    LabRead,
    Pharmacy,
    Queue,
    Consult,
    Duty,
    DoctorRead,
    PrintRequest,
    /// Ward nursing: vitals, nursing notes, IV running/completed (ward-scoped).
    Nursing,
}

impl Capability {
    pub const ALL: [Self; 15] = [
        Self::Authenticated,
        Self::Admin,
        Self::Desk,
        Self::Finance,
        Self::ClinicalRead,
        Self::Prescriber,
        Self::Lab,
        Self::LabRead,
        Self::Pharmacy,
        Self::Queue,
        Self::Consult,
        Self::Duty,
        Self::DoctorRead,
        Self::PrintRequest,
        Self::Nursing,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Authenticated => "authenticated",
            Self::Admin => "admin",
            Self::Desk => "desk",
            Self::Finance => "finance",
            Self::ClinicalRead => "clinical_read",
            Self::Prescriber => "prescriber",
            Self::Lab => "lab",
            Self::LabRead => "lab_read",
            Self::Pharmacy => "pharmacy",
            Self::Queue => "queue",
            Self::Consult => "consult",
            Self::Duty => "duty",
            Self::DoctorRead => "doctor_read",
            Self::PrintRequest => "print_request",
            Self::Nursing => "nursing",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|capability| capability.as_str() == value)
    }

    /// The ceiling a role may never exceed. Clinical profiles cannot gain
    /// finance, desk or admin capabilities even if a client sends them.
    pub fn ceiling(profile: RoleProfile) -> &'static [Self] {
        match profile {
            RoleProfile::Admin => &Self::ALL,
            RoleProfile::Reception => &[
                Self::Authenticated,
                Self::Desk,
                Self::Finance,
                Self::ClinicalRead,
                Self::Prescriber,
                Self::LabRead,
                Self::Queue,
                Self::PrintRequest,
            ],
            RoleProfile::Doctor => &[
                Self::Authenticated,
                Self::ClinicalRead,
                Self::Prescriber,
                Self::LabRead,
                Self::Queue,
                Self::Consult,
                Self::Duty,
                Self::DoctorRead,
                Self::PrintRequest,
            ],
            RoleProfile::Lab => &[
                Self::Authenticated,
                Self::Lab,
                Self::LabRead,
                Self::PrintRequest,
            ],
            RoleProfile::Pharmacy => &[Self::Authenticated, Self::Pharmacy],
            RoleProfile::Accountant => &[Self::Authenticated, Self::Finance],
            // Ward nurses: no money, no desk, no clinical-wide reads.
            RoleProfile::Nurse => &[Self::Authenticated, Self::Nursing],
            // Cleaners: tasks and their own notifications only.
            RoleProfile::Cleaner => &[Self::Authenticated],
        }
    }

    pub fn allowed_for(profile: RoleProfile, capability: Self) -> bool {
        Self::ceiling(profile).contains(&capability)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleDefinition {
    pub code: String,
    pub label: String,
    pub profile: RoleProfile,
    pub active: bool,
    pub system: bool,
    pub sort_order: i64,
    pub permissions: Vec<Capability>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleProfileInfo {
    pub profile: RoleProfile,
    pub label: &'static str,
    pub allowed_permissions: &'static [Capability],
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateRole {
    pub code: String,
    pub label: String,
    pub profile: RoleProfile,
    pub permissions: Vec<Capability>,
    #[serde(default)]
    pub sort_order: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRole {
    pub label: String,
    pub active: bool,
    pub permissions: Vec<Capability>,
    pub sort_order: i64,
}
