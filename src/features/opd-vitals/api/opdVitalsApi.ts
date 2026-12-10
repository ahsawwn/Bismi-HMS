import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import { visitVitalsSchema } from "../schemas/opdVitalsSchema";

/** This visit's OPD vitals, newest first. Nurses record them on the phone. */
export function getVisitVitals(visitId: number) {
  return apiCall("GET", "/get_visit_vitals", { visitId }, z.array(visitVitalsSchema));
}
