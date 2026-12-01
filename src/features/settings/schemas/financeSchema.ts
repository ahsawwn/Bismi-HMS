import { z } from "zod";

const ascii = (max: number) =>
  z.string().trim().max(max).regex(/^[\x20-\x7e]*$/, "Use English letters, digits and symbols");
const phone = z
  .string()
  .trim()
  .max(20)
  .regex(/^[+0-9 -]*$/, "Use digits, spaces, dashes or a leading +");

export const financeFormSchema = z
  .object({
    raastEnabled: z.boolean(),
    raastMerchantId: ascii(40),
    raastMerchantName: ascii(25),
    raastMerchantCity: ascii(15),
    raastMcc: z.string().trim().regex(/^\d{4}$/, "Use 4 digits"),
    jazzcashEnabled: z.boolean(),
    jazzcashNumber: phone,
    easypaisaEnabled: z.boolean(),
    easypaisaNumber: phone,
    requireReference: z.boolean(),
  })
  .superRefine((values, ctx) => {
    const required = (on: boolean, names: Array<keyof typeof values>) => {
      for (const name of names) {
        if (on && values[name] === "") {
          ctx.addIssue({ code: "custom", path: [name], message: "Required while enabled" });
        }
      }
    };
    required(values.raastEnabled, ["raastMerchantId", "raastMerchantName", "raastMerchantCity"]);
    required(values.jazzcashEnabled, ["jazzcashNumber"]);
    required(values.easypaisaEnabled, ["easypaisaNumber"]);
  });
export type FinanceFormValues = z.infer<typeof financeFormSchema>;
