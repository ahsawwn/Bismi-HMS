import { z } from "zod";

import { idSchema } from "@/shared/schemas/primitives";

export const doctorNotificationSchema = z.object({
  id: idSchema,
  doctorId: idSchema,
  tokenId: idSchema.nullable(),
  kind: z.enum(["token_issued"]),
  title: z.string(),
  body: z.string(),
  readAt: z.string().nullable(),
  createdAt: z.string(),
});

export type DoctorNotification = z.infer<typeof doctorNotificationSchema>;
