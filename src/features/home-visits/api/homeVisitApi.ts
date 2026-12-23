import { apiCall } from "@/shared/lib/api";
import {
  homeVisitDefaultsSchema,
  homeVisitDetailSchema,
  scheduleHomeVisitInputSchema,
  scheduleHomeVisitResultSchema,
  type HomeVisitDefaults,
  type HomeVisitDetail,
  type ScheduleHomeVisitInput,
  type ScheduleHomeVisitResult,
} from "../schemas/homeVisitSchema";

export function scheduleHomeVisit(input: ScheduleHomeVisitInput): Promise<ScheduleHomeVisitResult> {
  return apiCall(
    "POST",
    "/schedule_home_visit",
    { input: scheduleHomeVisitInputSchema.parse(input) },
    scheduleHomeVisitResultSchema,
  );
}

/** The doctor's or nurse's own home-visit screen (also admin). */
export function getHomeVisit(visitId: number): Promise<HomeVisitDetail> {
  return apiCall("GET", "/get_home_visit", { visitId }, homeVisitDetailSchema);
}

/** Settings → Hospital defaults the dialog pre-fills (charge, duration). */
export function getHomeVisitDefaults(): Promise<HomeVisitDefaults> {
  return apiCall("GET", "/get_home_visit_defaults", {}, homeVisitDefaultsSchema);
}
