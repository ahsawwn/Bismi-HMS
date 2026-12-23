import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  cancelBloodRequest,
  createBloodRequest,
  discardBloodUnit,
  getBloodDashboard,
  getBloodSettings,
  getDonorScreening,
  getMatchCandidates,
  getPatientBlood,
  getVisitBlood,
  issueBloodUnits,
  listBloodRequests,
  listBloodUnits,
  listRequestCrossMatches,
  listTransfusions,
  matchBloodUnits,
  receiveBloodUnits,
  returnBloodUnit,
  reviewReaction,
  saveDonorScreening,
  setPatientHb,
  verifyCrossmatch,
} from "../api/bloodbankApi";
import type {
  CreateRequestInput,
  MatchUnitsInput,
  ReceiveUnitsInput,
  SaveDonorScreeningInput,
  TransfusionFilter,
  UnitFilter,
} from "../schemas/bloodbankSchema";

export const bloodKeys = {
  all: ["bloodbank"] as const,
  dashboard: () => [...bloodKeys.all, "dashboard"] as const,
  settings: () => [...bloodKeys.all, "settings"] as const,
  units: (filter: UnitFilter) => [...bloodKeys.all, "units", filter] as const,
  requests: (status: string | null) => [...bloodKeys.all, "requests", status] as const,
  crossMatches: (requestId: number) => [...bloodKeys.all, "cross-matches", requestId] as const,
  candidates: (requestId: number, group: string | null) =>
    [...bloodKeys.all, "candidates", requestId, group] as const,
  transfusions: (filter: TransfusionFilter) => [...bloodKeys.all, "transfusions", filter] as const,
  visit: (visitId: number) => [...bloodKeys.all, "visit", visitId] as const,
  patient: (patientId: number) => [...bloodKeys.all, "patient", patientId] as const,
  screening: (unitId: number) => [...bloodKeys.all, "screening", unitId] as const,
};

/** Every blood bank write refreshes every blood bank view: statuses ripple. */
function useBloodMutation<TArgs, TResult>(fn: (args: TArgs) => Promise<TResult>) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: fn,
    onSuccess: () => client.invalidateQueries({ queryKey: bloodKeys.all }),
  });
}

export const useBloodDashboard = () =>
  useQuery({ queryKey: bloodKeys.dashboard(), queryFn: getBloodDashboard, refetchInterval: 60_000 });

export const useBloodSettings = () => useQuery({ queryKey: bloodKeys.settings(), queryFn: getBloodSettings });

export const useBloodUnits = (filter: UnitFilter) =>
  useQuery({ queryKey: bloodKeys.units(filter), queryFn: () => listBloodUnits(filter) });

export const useBloodRequests = (status: string | null) =>
  useQuery({ queryKey: bloodKeys.requests(status), queryFn: () => listBloodRequests(status), refetchInterval: 30_000 });

export const useRequestCrossMatches = (requestId: number) =>
  useQuery({ queryKey: bloodKeys.crossMatches(requestId), queryFn: () => listRequestCrossMatches(requestId) });

export const useMatchCandidates = (requestId: number, group: string | null) =>
  useQuery({ queryKey: bloodKeys.candidates(requestId, group), queryFn: () => getMatchCandidates(requestId, group) });

export const useTransfusions = (filter: TransfusionFilter) =>
  useQuery({ queryKey: bloodKeys.transfusions(filter), queryFn: () => listTransfusions(filter), refetchInterval: 30_000 });

export const useVisitBlood = (visitId: number) =>
  useQuery({ queryKey: bloodKeys.visit(visitId), queryFn: () => getVisitBlood(visitId), refetchInterval: 30_000 });

export const usePatientBlood = (patientId: number) =>
  useQuery({ queryKey: bloodKeys.patient(patientId), queryFn: () => getPatientBlood(patientId) });

export const useReceiveUnits = () => useBloodMutation((input: ReceiveUnitsInput) => receiveBloodUnits(input));

export const useDiscardUnit = () =>
  useBloodMutation(({ unitId, reason }: { unitId: number; reason: string }) => discardBloodUnit(unitId, reason));

export const useReturnUnit = () =>
  useBloodMutation(({ unitId, reason }: { unitId: number; reason: string }) => returnBloodUnit(unitId, reason));

export const useCreateRequest = () => useBloodMutation((input: CreateRequestInput) => createBloodRequest(input));

export const useCancelRequest = () =>
  useBloodMutation(({ requestId, reason }: { requestId: number; reason: string }) =>
    cancelBloodRequest(requestId, reason));

export const useMatchUnits = () => useBloodMutation((input: MatchUnitsInput) => matchBloodUnits(input));

export const useVerifyCrossmatch = () => useBloodMutation((crossMatchId: number) => verifyCrossmatch(crossMatchId));

export const useIssueUnits = () =>
  useBloodMutation(({ requestId, unitIds }: { requestId: number; unitIds: number[] }) =>
    issueBloodUnits(requestId, unitIds));

export const useReviewReaction = () =>
  useBloodMutation(({ transfusionId, notes }: { transfusionId: number; notes: string | null }) =>
    reviewReaction(transfusionId, notes));

export const useDonorScreening = (unitId: number) =>
  useQuery({ queryKey: bloodKeys.screening(unitId), queryFn: () => getDonorScreening(unitId) });

export const useSaveDonorScreening = () =>
  useBloodMutation((input: SaveDonorScreeningInput) => saveDonorScreening(input));

export const useSetPatientHb = () =>
  useBloodMutation(({ requestId, hb }: { requestId: number; hb: number }) => setPatientHb(requestId, hb));
