import { useState } from "react";
import { FileText, Receipt } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { StatCard } from "@/shared/components/layout/StatCard";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { InvoiceDialog } from "./components/InvoiceDialog";
import { invoiceColumns } from "./components/invoice-columns";
import { useInvoices } from "./hooks/useInvoices";
import { formatMoney } from "@/shared/lib/utils";
import type { Invoice } from "./schemas/invoiceSchema";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function InvoicesPage() {
  const invoices = useInvoices();
  const [selected, setSelected] = useState<Invoice | null>(null);
  const [open, setOpen] = useState(false);
  const total = (invoices.data ?? []).reduce((sum, invoice) => sum + invoice.totalPaise, 0);

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Invoices"
        description="Numbers are assigned once when a visit is completed. Open an invoice to print its PDF."
      />
      <div className="grid gap-4 sm:grid-cols-3">
        <StatCard icon={Receipt} label="Total billed" value={formatMoney(total)} loading={invoices.isPending} />
        <StatCard icon={FileText} label="Invoices" value={invoices.data?.length ?? 0} loading={invoices.isPending} />
      </div>
      {!invoices.isPending && invoices.data?.length === 0 ? (
        <EmptyState
          icon={FileText}
          title="No invoices yet"
          description="Complete a visit to issue an invoice automatically."
        />
      ) : (
        <DataTable
          columns={invoiceColumns((invoice) => {
            setSelected(invoice);
            setOpen(true);
          })}
          data={invoices.data ?? []}
          isLoading={invoices.isPending}
          searchKey="invoiceNumber"
          searchPlaceholder="Search invoices…"
        />
      )}
      <InvoiceDialog
        invoice={selected}
        open={open}
        onOpenChange={(next) => {
          setOpen(next);
          if (!next) setSelected(null);
        }}
      />
    </PageContainer>
  );
}
