import { z } from "zod";

import { apiCall, apiDownload } from "@/shared/lib/api";
import { openHostPdf, openPdfBlob } from "@/shared/lib/pdf";
import { getServerUrl } from "@/shared/lib/serverConfig";
import { isTauri } from "@/shared/lib/tauri";
import type { DeliveryFormValues, PregnancyFormValues, UltrasoundFormValues } from "../schemas/gynecForms";
import {
  ancVisitSchema,
  drugSafetySchema,
  gynecContextSchema,
  obstetricRecordSchema,
  pregnancySchema,
  ultrasoundImageSchema,
  ultrasoundReportSchema,
  type AncValues,
} from "../schemas/gynecSchema";

const reasons = (text: string) => text.split(/\n|,/).map((r) => r.trim()).filter(Boolean);
const pregnancyPayload = (v: PregnancyFormValues) => ({
  lmpDate: v.lmpDate,
  eddByScan: v.eddByScan,
  gravida: v.gravida,
  para: v.para,
  abortions: v.abortions,
  living: v.living,
  bloodGroup: v.bloodGroup,
  highRisk: v.highRisk,
  highRiskReasons: v.highRisk ? reasons(v.highRiskReasons) : [],
});

export const getGynecContext = (visitId: number) =>
  apiCall("GET", "/get_gynec_context", { visitId }, gynecContextSchema);

export const getObstetricRecord = (patientId: number) =>
  apiCall("GET", "/get_obstetric_record", { patientId }, obstetricRecordSchema);

export const listPregnancies = (patientId: number) =>
  apiCall("GET", "/list_pregnancies", { patientId }, z.array(pregnancySchema));

export const createPregnancy = (patientId: number, v: PregnancyFormValues) =>
  apiCall("POST", "/create_pregnancy", { input: { patientId, ...pregnancyPayload(v) } }, pregnancySchema);

export const updatePregnancy = (pregnancyId: number, v: PregnancyFormValues) =>
  apiCall("POST", "/update_pregnancy", { pregnancyId, input: pregnancyPayload(v) }, pregnancySchema);

export const closePregnancy = (pregnancyId: number, status: string, note: string | null) =>
  apiCall("POST", "/close_pregnancy", { pregnancyId, input: { status, note } }, pregnancySchema);

export const recordDelivery = (pregnancyId: number, v: DeliveryFormValues) =>
  apiCall("POST", "/record_delivery", { pregnancyId, input: v }, pregnancySchema);

export const recordAncVisit = (pregnancyId: number, visitId: number, input: AncValues) =>
  apiCall("POST", "/record_anc_visit", { pregnancyId, visitId, input }, ancVisitSchema);

type UltrasoundTarget = { patientId: number; visitId: number | null };
export const createUltrasound = (target: UltrasoundTarget, v: UltrasoundFormValues) =>
  apiCall("POST", "/create_ultrasound_report", { input: { ...target, ...v } }, ultrasoundReportSchema);

export const updateUltrasound = (reportId: number, target: UltrasoundTarget, v: UltrasoundFormValues) =>
  apiCall("POST", "/update_ultrasound_report", { reportId, input: { ...target, ...v } }, ultrasoundReportSchema);

export const signUltrasound = (reportId: number) =>
  apiCall("POST", "/sign_ultrasound_report", { reportId }, ultrasoundReportSchema);

export const reopenUltrasound = (reportId: number, reason: string) =>
  apiCall("POST", "/reopen_ultrasound_report", { reportId, reason }, ultrasoundReportSchema);

export const addUltrasoundImages = (reportId: number, images: { mime: string; data: string }[]) =>
  apiCall("POST", "/add_ultrasound_images", { reportId, images }, ultrasoundReportSchema);

export const removeUltrasoundImage = (reportId: number, index: number) =>
  apiCall("POST", "/remove_ultrasound_image", { reportId, index }, ultrasoundReportSchema);

export const getUltrasoundImage = (reportId: number, index: number) =>
  apiCall("GET", "/get_ultrasound_image", { reportId, index }, ultrasoundImageSchema);

export const checkDrugs = (drugNames: string[], pregnancyWeeks: number | null) =>
  apiCall("POST", "/check_drugs_pregnancy_safety", { drugNames, pregnancyWeeks }, z.array(drugSafetySchema));

/** A4 to the desk printer: the desktop opens the host file, LAN browsers download it. */
export async function openUltrasoundReport(reportId: number): Promise<void> {
  const doc = { kind: "us_report", refTable: "ultrasound_report", refId: reportId } as const;
  if (isTauri() && (await getServerUrl()) === null) {
    await openHostPdf(await apiCall("POST", "/generate_ultrasound_report", { reportId }, z.string().min(1)), doc);
    return;
  }
  await openPdfBlob(await apiDownload(`/ultrasound-report/${reportId}`), `ultrasound-${reportId}.pdf`, doc);
}
