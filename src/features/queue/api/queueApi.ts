import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  callNextTokenBodySchema,
  callNextTokenInputSchema,
  issueTokenBodySchema,
  issueTokenInputSchema,
  queueDisplaySchema,
  queueFilterSchema,
  queueQueryBodySchema,
  setTokenStatusBodySchema,
  setTokenStatusInputSchema,
  visitTokenSchema,
  type CallNextTokenInput,
  type IssueTokenInput,
  type QueueDisplay,
  type QueueFilter,
  type SetTokenStatusInput,
  type VisitToken,
} from "../schemas/queueSchema";

export const QUEUE_DISPLAY_PATH = "/get_queue_display";

export function issueToken(input: IssueTokenInput): Promise<VisitToken> {
  const values = issueTokenInputSchema.parse(input);
  const body = issueTokenBodySchema.parse({
    input: {
      visit_id: values.visitId,
      doctor_id: values.doctorId,
      business_date: values.businessDate,
    },
  });
  return apiCall("POST", "/issue_token", body, visitTokenSchema);
}

export function listQueue(filter: QueueFilter): Promise<VisitToken[]> {
  const values = queueFilterSchema.parse(filter);
  const body = queueQueryBodySchema.parse({
    business_date: values.businessDate,
    doctor_id: values.doctorId,
  });
  return apiCall("GET", "/list_queue", body, z.array(visitTokenSchema));
}

export function callNextToken(input: CallNextTokenInput): Promise<VisitToken | null> {
  const values = callNextTokenInputSchema.parse(input);
  const body = callNextTokenBodySchema.parse({
    doctor_id: values.doctorId,
    business_date: values.businessDate,
  });
  return apiCall("POST", "/call_next_token", body, visitTokenSchema.nullable());
}

export function setTokenStatus(input: SetTokenStatusInput): Promise<VisitToken> {
  const values = setTokenStatusInputSchema.parse(input);
  const body = setTokenStatusBodySchema.parse(values);
  return apiCall("POST", "/set_token_status", body, visitTokenSchema);
}

/** Public route: no bearer token required on web, command-backed in Tauri. */
export function getQueueDisplay(filter: QueueFilter): Promise<QueueDisplay> {
  const values = queueFilterSchema.parse(filter);
  const body = queueQueryBodySchema.parse({
    business_date: values.businessDate,
    doctor_id: values.doctorId,
  });
  return apiCall("GET", QUEUE_DISPLAY_PATH, body, queueDisplaySchema);
}
