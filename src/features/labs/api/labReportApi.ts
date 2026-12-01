import { getPatient } from "@/features/patients/api/patientApi";
import { getPrintPreferences } from "@/features/settings/api/settingsApi";
import { getVisit } from "@/features/visits/api/visitApi";
import { labReportInput } from "../lib/lab-report-input";
import { getLabOrder, listLabProfiles, listLabTests, listPatientLabOrders } from "./labApi";

/** Everything the printed report needs, merged from the existing endpoints. */
export async function getLabReportData(labOrderId: number): Promise<Record<string, unknown>> {
  const order = await getLabOrder(labOrderId);
  const { patientId } = order;
  const [visit, patient, patientOrders, tests, profiles, signatory] = await Promise.all([
    getVisit(order.visitId),
    patientId === null ? null : getPatient(patientId),
    patientId === null ? [] : listPatientLabOrders(patientId),
    listLabTests(),
    listLabProfiles(),
    getPrintPreferences(),
  ]);
  return labReportInput({ order, visit, patient, patientOrders, tests, profiles, signatory });
}
