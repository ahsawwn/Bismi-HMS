import { useQuery } from "@tanstack/react-query";

import { getInvoice, listInvoices } from "../api/invoiceApi";

export const invoiceKeys = {
  all: ["invoices"] as const,
  list: () => [...invoiceKeys.all, "list"] as const,
  detail: (id: number) => [...invoiceKeys.all, "detail", id] as const,
};

export function useInvoices() {
  return useQuery({ queryKey: invoiceKeys.list(), queryFn: listInvoices });
}

export function useInvoice(id: number) {
  return useQuery({
    queryKey: invoiceKeys.detail(id),
    queryFn: () => getInvoice(id),
    enabled: Number.isFinite(id) && id > 0,
  });
}
