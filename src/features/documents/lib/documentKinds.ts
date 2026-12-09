import {
  Droplet, FileHeart, FileText, FlaskConical, Pill, Receipt, ScanLine, Scissors, Syringe, Ticket,
  type LucideIcon,
} from "lucide-react";

import { DOCUMENT_KINDS, type DocumentKind } from "@/shared/lib/documents";

const LABELS: Record<DocumentKind, string> = {
  prescription: "Prescription",
  lab_report: "Lab report",
  invoice_a4: "Invoice (A4)",
  invoice_a4_half: "Invoice (half A4)",
  invoice_80mm: "Receipt (80mm)",
  token: "Token slip",
  iv_slip: "IV slip",
  us_report: "Ultrasound report",
  operative_notes: "Operative notes",
  surgical_checklist: "Safety checklist",
  ot_booking: "OT booking slip",
  transfusion: "Transfusion record",
  cross_match: "Cross-match report",
  blood_issue: "Blood issue slip",
  patient_statement: "Patient statement",
  patient_summary: "Patient summary",
  visit_packet: "Visit packet",
  walkin_lab_receipt: "Walk-in lab receipt",
};

const ICONS: Partial<Record<DocumentKind, LucideIcon>> = {
  prescription: Pill,
  lab_report: FlaskConical,
  invoice_a4: Receipt,
  invoice_a4_half: Receipt,
  invoice_80mm: Receipt,
  patient_statement: Receipt,
  token: Ticket,
  iv_slip: Syringe,
  us_report: ScanLine,
  operative_notes: Scissors,
  surgical_checklist: Scissors,
  ot_booking: Scissors,
  transfusion: Droplet,
  cross_match: Droplet,
  blood_issue: Droplet,
  patient_summary: FileHeart,
  walkin_lab_receipt: Receipt,
};

const isKind = (kind: string): kind is DocumentKind => (DOCUMENT_KINDS as readonly string[]).includes(kind);

export const kindLabel = (kind: string) => (isKind(kind) ? LABELS[kind] : kind);
export const kindIcon = (kind: string): LucideIcon => (isKind(kind) ? ICONS[kind] : undefined) ?? FileText;

const REF_PREFIX: Record<string, string> = {
  visit: "Visit", patient: "Patient", lab_order: "Lab order", surgery: "Surgery",
  ultrasound_report: "Ultrasound", blood_request: "Blood request", transfusion: "Transfusion",
};

/** "Visit #142" — also what the Documents search matches. */
export function refLabel(refTable: string | null, refId: number | null): string {
  if (!refTable || refId === null) return "—";
  return `${REF_PREFIX[refTable] ?? refTable} #${refId}`;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}
