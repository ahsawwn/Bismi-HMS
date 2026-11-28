import { lazy, Suspense, type ReactNode } from "react";
import { createBrowserRouter } from "react-router-dom";

import { RequireAuth } from "@/features/auth/components/RequireAuth";
import { RoleGate } from "@/features/auth/components/RoleGate";
import { RouteSkeleton } from "@/shared/components/layout/RouteSkeleton";
import { MainLayout } from "./layouts/MainLayout";

const ChangePasswordPage = lazy(() => import("@/features/auth/ChangePasswordPage"));
const DailyRecordDetailPage = lazy(() => import("@/features/daily-records/DailyRecordDetailPage"));
const DailyRecordsPage = lazy(() => import("@/features/daily-records/DailyRecordsPage"));
const DashboardPage = lazy(() => import("@/features/dashboard/DashboardPage"));
const DoctorsPage = lazy(() => import("@/features/doctors/DoctorsPage"));
const DoctorQueuePage = lazy(() => import("@/features/queue/DoctorQueuePage"));
const ExpensesPage = lazy(() => import("@/features/expenses/ExpensesPage"));
const IncomePage = lazy(() => import("@/features/income/IncomePage"));
const InvoicesPage = lazy(() => import("@/features/invoices/InvoicesPage"));
const IpdPage = lazy(() => import("@/features/ipd/IpdPage"));
const LabIntakePage = lazy(() => import("@/features/labs/LabIntakePage"));
const LabProfilesPage = lazy(() => import("@/features/labs/LabProfilesPage"));
const LabsPage = lazy(() => import("@/features/labs/LabsPage"));
const LabTestsPage = lazy(() => import("@/features/labs/LabTestsPage"));
const LoginPage = lazy(() => import("@/features/auth/LoginPage"));
const OwnerPage = lazy(() => import("@/features/owner/OwnerPage"));
const PatientDetailPage = lazy(() => import("@/features/patients/PatientDetailPage"));
const PatientsPage = lazy(() => import("@/features/patients/PatientsPage"));
const PayrollPage = lazy(() => import("@/features/payroll/PayrollPage"));
const PharmacyPage = lazy(() => import("@/features/pharmacy/PharmacyPage"));
const PrintApprovalsPage = lazy(() => import("@/features/print-requests/PrintApprovalsPage"));
const PrintInboxPage = lazy(() => import("@/features/print-requests/PrintInboxPage"));
const PdfTemplateEditorPage = lazy(
  () => import("@/features/settings/PdfTemplateEditorPage"),
);
const QueueDisplayPage = lazy(() => import("@/features/queue/QueueDisplayPage"));
const QueuePage = lazy(() => import("@/features/queue/QueuePage"));
const ReportsPage = lazy(() => import("@/features/reports/ReportsPage"));
const SettingsPage = lazy(() => import("@/features/settings/SettingsPage"));
const SetupPage = lazy(() => import("@/features/auth/SetupPage"));
const StaffPage = lazy(() => import("@/features/staff/StaffPage"));
const UsersPage = lazy(() => import("@/features/users/UsersPage"));
const VisitDetailPage = lazy(() => import("@/features/visits/VisitDetailPage"));
const VisitsPage = lazy(() => import("@/features/visits/VisitsPage"));

const withSuspense = (element: ReactNode) => (
  <Suspense fallback={<RouteSkeleton />}>{element}</Suspense>
);

export const router = createBrowserRouter([
  { path: "/setup", element: withSuspense(<SetupPage />) },
  { path: "/login", element: withSuspense(<LoginPage />) },
  { path: "/queue-display", element: withSuspense(<QueueDisplayPage />) },
  {
    element: <RequireAuth />,
    children: [
      { path: "/change-password", element: withSuspense(<ChangePasswordPage />) },
      {
        path: "/",
        element: (
          <RoleGate>
            <MainLayout />
          </RoleGate>
        ),
        children: [
          { index: true, element: <VisitsPage /> },
          { path: "patients", element: <PatientsPage /> },
          { path: "patients/:id", element: <PatientDetailPage /> },
          { path: "labs", element: <LabsPage /> },
          { path: "labs/intake", element: <LabIntakePage /> },
          { path: "labs/tests", element: <LabTestsPage /> },
          { path: "labs/profiles", element: <LabProfilesPage /> },
          { path: "lab/print-approvals", element: <PrintApprovalsPage /> },
          { path: "print-inbox", element: <PrintInboxPage /> },
          { path: "owner", element: <OwnerPage /> },
          { path: "ipd", element: <IpdPage /> },
          { path: "pharmacy", element: <PharmacyPage /> },
          { path: "invoices", element: <InvoicesPage /> },
          { path: "dashboard", element: <DashboardPage /> },
          { path: "visits", element: <VisitsPage /> },
          { path: "visits/:id", element: <VisitDetailPage /> },
          { path: "daily-records", element: <DailyRecordsPage /> },
          { path: "daily-records/:date", element: <DailyRecordDetailPage /> },
          { path: "reports", element: <ReportsPage /> },
          { path: "expenses", element: <ExpensesPage /> },
          { path: "income", element: <IncomePage /> },
          { path: "payroll", element: <PayrollPage /> },
          { path: "settings", element: <SettingsPage /> },
          { path: "queue", element: <QueuePage /> },
          { path: "doctor/queue", element: <DoctorQueuePage /> },
          { path: "settings/doctors", element: <DoctorsPage /> },
          { path: "settings/staff", element: <StaffPage /> },
          { path: "settings/users", element: <UsersPage /> },
          {
            path: "settings/templates/:kind/edit",
            element: withSuspense(<PdfTemplateEditorPage />),
          },
        ],
      },
    ],
  },
]);
