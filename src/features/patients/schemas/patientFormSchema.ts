import { z } from "zod";

import { isoDateSchema } from "@/shared/schemas/primitives";
import { formatMobile, isCnic, isMobile, titleCase } from "../lib/identity";
import { BLOOD_GROUPS, GENDERS, type Patient, type PatientFields } from "./patientSchema";

/** Why a patient has no CNIC; one tap at the desk, or typed. */
export const WALK_IN_REASONS = ["Emergency", "Child (no CNIC)", "CNIC not brought", "Foreign national"];

const text = (max: number) => z.string().max(max);

const fields = z.object({
  noCnic: z.boolean(),
  cnic: text(15),
  cnicReason: text(200),
  name: z.string().trim().min(1, "Enter the patient's name").max(100),
  phone: text(20),
  altPhone: text(20),
  gender: z.enum(["", ...GENDERS]),
  ageMode: z.enum(["age", "dob"]),
  age: text(3),
  dateOfBirth: isoDateSchema.nullable(),
  address: text(500),
  bloodGroup: z.enum(["", ...BLOOD_GROUPS]),
  allergies: text(500),
  chronicConditions: text(500),
  notes: text(1000),
  cnicChangeReason: text(300),
});
export type PatientFormValues = z.infer<typeof fields>;

const validAge = (age: string) => /^\d{1,3}$/.test(age) && Number(age) <= 150;

/** New patients: CNIC or a reason, gender, and an age or date of birth. */
export const newPatientFormSchema = fields.superRefine((value, context) => {
  const issue = (path: keyof PatientFormValues, message: string) =>
    context.addIssue({ code: "custom", path: [path], message });
  if (value.noCnic) {
    if (!value.cnicReason.trim()) issue("cnicReason", "Say why there is no CNIC");
  } else if (!isCnic(value.cnic)) {
    issue("cnic", "Enter all 13 digits, or tick “No CNIC (walk-in)”");
  }
  if (value.phone && !isMobile(value.phone)) issue("phone", "Enter a mobile like 0300-1234567");
  if (!value.gender) issue("gender", "Choose a gender");
  if (value.ageMode === "age" && !validAge(value.age)) issue("age", "Enter the age in years (0-150)");
  if (value.ageMode === "dob" && !value.dateOfBirth) issue("dateOfBirth", "Choose the date of birth");
});

/** Old records may lack any of these, so an edit only checks what changed. */
export function editPatientFormSchema(patient: Patient) {
  return fields.superRefine((value, context) => {
    const issue = (path: keyof PatientFormValues, message: string) =>
      context.addIssue({ code: "custom", path: [path], message });
    const cnicChanged = value.cnic !== (patient.cnic ?? "");
    if (cnicChanged && value.cnic && !isCnic(value.cnic)) issue("cnic", "Enter all 13 digits");
    if (cnicChanged && patient.cnic) {
      if (value.cnicChangeReason.trim().length < 3) issue("cnicChangeReason", "Say why the CNIC changes");
      if (!value.cnic && !value.cnicReason.trim()) issue("cnicReason", "Say why there is no CNIC");
    }
    const phoneChanged = value.phone !== (patient.phone ?? "");
    if (phoneChanged && value.phone && !isMobile(value.phone)) {
      issue("phone", "Enter a mobile like 0300-1234567");
    }
    if (value.age && !validAge(value.age)) issue("age", "Enter the age in years (0-150)");
    if (!/^[+0-9 -]*$/.test(value.altPhone)) issue("altPhone", "Use digits, spaces, dashes or a leading +");
  });
}

export const EMPTY_PATIENT_FORM: PatientFormValues = {
  noCnic: false,
  cnic: "",
  cnicReason: "",
  name: "",
  phone: "",
  altPhone: "",
  gender: "",
  ageMode: "age",
  age: "",
  dateOfBirth: null,
  address: "",
  bloodGroup: "",
  allergies: "",
  chronicConditions: "",
  notes: "",
  cnicChangeReason: "",
};

export function formFromPatient(patient: Patient): PatientFormValues {
  return {
    noCnic: false,
    cnic: patient.cnic ?? "",
    cnicReason: patient.cnicReason ?? "",
    name: patient.name,
    phone: patient.phone ?? "",
    altPhone: patient.altPhone ?? "",
    gender: patient.gender ?? "",
    ageMode: patient.dateOfBirth ? "dob" : "age",
    age: patient.ageYears?.toString() ?? "",
    dateOfBirth: patient.dateOfBirth,
    address: patient.address ?? "",
    bloodGroup: patient.bloodGroup ?? "",
    allergies: patient.allergies ?? "",
    chronicConditions: patient.chronicConditions ?? "",
    notes: patient.notes ?? "",
    cnicChangeReason: "",
  };
}

const orNull = (value: string) => value.trim() || null;

/** `isNew` tidies the name; an edit keeps it exactly as typed. */
export function fieldsFromForm(value: PatientFormValues, isNew: boolean): PatientFields {
  const byAge = value.ageMode === "age";
  const phone = formatMobile(value.phone);
  const cnic = value.noCnic ? null : orNull(value.cnic);
  return {
    name: isNew ? titleCase(value.name) : value.name.trim(),
    phone: isMobile(phone) ? phone : orNull(value.phone),
    altPhone: orNull(value.altPhone),
    cnic,
    cnicReason: cnic ? null : orNull(value.cnicReason),
    gender: value.gender || null,
    dateOfBirth: byAge ? null : value.dateOfBirth,
    ageYears: byAge && value.age ? Number(value.age) : null,
    address: orNull(value.address),
    bloodGroup: value.bloodGroup || null,
    allergies: orNull(value.allergies),
    chronicConditions: orNull(value.chronicConditions),
    notes: orNull(value.notes),
  };
}
