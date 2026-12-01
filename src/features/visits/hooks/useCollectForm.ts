import { useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm, useWatch } from "react-hook-form";
import { z } from "zod";

import { needsPhoneConfirmation, paymentMethodSchema } from "@/features/payments/lib/methods";
import { paiseFromRupees, rupeesFromPaise } from "@/shared/components/ui/money-input";

function collectSchema(balancePaise: number, requireReference: boolean) {
  return z
    .object({
      // Rupees as typed; converted to paise on submit.
      amountRupees: z
        .string()
        .refine((value) => paiseFromRupees(value) > 0, "Enter an amount")
        .refine((value) => !(paiseFromRupees(value) > balancePaise), "Amount exceeds balance"),
      method: paymentMethodSchema,
      reference: z.string().max(100),
      notes: z.string().max(300),
    })
    .refine(
      (value) => !requireReference || value.method === "cash" || value.reference.trim() !== "",
      { path: ["reference"], message: "Enter the reference for this payment" },
    );
}

export function useCollectForm(balancePaise: number, requireReference: boolean) {
  const form = useForm<z.infer<ReturnType<typeof collectSchema>>>({
    resolver: zodResolver(collectSchema(balancePaise, requireReference)),
    defaultValues: {
      amountRupees: rupeesFromPaise(balancePaise),
      method: "cash",
      reference: "",
      notes: "",
    },
  });
  const [amountRupees, method] = useWatch({
    control: form.control,
    name: ["amountRupees", "method"],
  });
  // A confirmation covers one exact amount and method; changing either drops it.
  const key = `${method}:${paiseFromRupees(amountRupees)}`;
  const [confirmedKey, setConfirmedKey] = useState("");

  return {
    form,
    method,
    amountRupees,
    needsConfirm: needsPhoneConfirmation(method),
    confirmed: confirmedKey === key,
    setConfirmed: (confirmed: boolean) => setConfirmedKey(confirmed ? key : ""),
    setMethod: (value: string) => {
      form.setValue("method", paymentMethodSchema.parse(value), { shouldDirty: true });
      form.setValue("reference", "");
      form.clearErrors("reference");
    },
  };
}
