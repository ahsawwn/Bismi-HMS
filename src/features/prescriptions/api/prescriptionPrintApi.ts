import { apiCall } from "@/shared/lib/api";
import { prescriptionPrintSchema, type PrescriptionPrint } from "@/shared/lib/prescription/data";
import { idSchema } from "@/shared/schemas/primitives";

/** The newest prescription on a visit, shaped for the A4 template. */
export function getPrescriptionPrintData(visitId: number): Promise<PrescriptionPrint> {
  return apiCall(
    "GET",
    "/get_prescription_print_data",
    { visitId: idSchema.parse(visitId) },
    prescriptionPrintSchema,
  );
}
