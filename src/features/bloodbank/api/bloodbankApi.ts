import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  bloodRequestSchema,
  bloodUnitSchema,
  crossMatchSchema,
  dashboardSchema,
  donorScreeningSchema,
  matchCandidatesSchema,
  settingsSchema,
  transfusionSchema,
  visitBloodSchema,
  type CreateRequestInput,
  type MatchUnitsInput,
  type ReceiveUnitsInput,
  type SaveDonorScreeningInput,
  type TransfusionFilter,
  type UnitFilter,
} from "../schemas/bloodbankSchema";

const blank = (value: string) => (value.trim() === "" ? null : value.trim());

export const getBloodDashboard = () => apiCall("GET", "/get_bloodbank_dashboard", undefined, dashboardSchema);

export const getBloodSettings = () => apiCall("GET", "/get_bloodbank_settings", undefined, settingsSchema);

export const listBloodUnits = (filter: UnitFilter) =>
  apiCall("GET", "/list_blood_units", { filter }, z.array(bloodUnitSchema));

export const receiveBloodUnits = (input: ReceiveUnitsInput) =>
  apiCall(
    "POST",
    "/receive_blood_units",
    {
      input: {
        sourceBloodBank: blank(input.sourceBloodBank),
        sourceRef: blank(input.sourceRef),
        units: input.units.map((unit) => ({ ...unit, notes: blank(unit.notes) })),
      },
    },
    z.array(bloodUnitSchema),
  );

export const discardBloodUnit = (unitId: number, reason: string) =>
  apiCall("POST", "/discard_blood_unit", { unitId, reason }, bloodUnitSchema);

export const returnBloodUnit = (unitId: number, reason: string) =>
  apiCall("POST", "/return_blood_unit", { unitId, reason }, bloodUnitSchema);

export const listBloodRequests = (status: string | null) =>
  apiCall("GET", "/list_blood_requests", { status }, z.array(bloodRequestSchema));

export const listRequestCrossMatches = (requestId: number) =>
  apiCall("GET", "/list_request_cross_matches", { requestId }, z.array(crossMatchSchema));

export const createBloodRequest = (input: CreateRequestInput) =>
  apiCall(
    "POST",
    "/create_blood_request",
    { input: { ...input, indication: blank(input.indication), notes: blank(input.notes) } },
    bloodRequestSchema,
  );

export const cancelBloodRequest = (requestId: number, reason: string) =>
  apiCall("POST", "/cancel_blood_request", { requestId, reason }, bloodRequestSchema);

export const getMatchCandidates = (requestId: number, patientBloodGroup: string | null) =>
  apiCall("GET", "/get_match_candidates", { requestId, patientBloodGroup }, matchCandidatesSchema);

export const matchBloodUnits = (input: MatchUnitsInput) =>
  apiCall("POST", "/match_blood_units", { input }, z.array(crossMatchSchema));

export const verifyCrossmatch = (crossMatchId: number) =>
  apiCall("POST", "/verify_crossmatch", { crossMatchId }, crossMatchSchema);

export const issueBloodUnits = (requestId: number, unitIds: number[]) =>
  apiCall("POST", "/issue_blood_units", { requestId, unitIds }, z.array(crossMatchSchema));

export const getVisitBlood = (visitId: number) =>
  apiCall("GET", "/get_visit_blood", { visitId }, visitBloodSchema);

export const getPatientBlood = (patientId: number) =>
  apiCall("GET", "/get_patient_blood", { patientId }, visitBloodSchema);

export const listTransfusions = (filter: TransfusionFilter) =>
  apiCall("GET", "/list_transfusions", { filter }, z.array(transfusionSchema));

export const reviewReaction = (transfusionId: number, notes: string | null) =>
  apiCall("POST", "/review_transfusion_reaction", { transfusionId, notes }, transfusionSchema);

export const getDonorScreening = (unitId: number) =>
  apiCall("GET", "/get_donor_screening", { unitId }, donorScreeningSchema.nullable());

export const saveDonorScreening = (input: SaveDonorScreeningInput) =>
  apiCall("POST", "/save_donor_screening", { input }, donorScreeningSchema);

export const setPatientHb = (requestId: number, hb: number) =>
  apiCall("POST", "/set_patient_hb", { input: { requestId, hb } }, z.boolean());
