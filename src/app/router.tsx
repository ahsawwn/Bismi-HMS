import { Suspense, type ReactNode } from "react";
import { Navigate, createBrowserRouter } from "react-router-dom";

import { RequireAuth } from "@/features/auth/components/RequireAuth";
import { RoleGate } from "@/features/auth/components/RoleGate";
import { RouteSkeleton } from "@/shared/components/layout/RouteSkeleton";
import { lazyWithRetry } from "./lazyWithRetry";
import { MainLayout } from "./layouts/MainLayout";
import RouteError from "./RouteError";
import { RootLayout } from "./RootLayout";

const HomePage = lazyWithRetry(() => import("@/features/home/HomePage"));
const ConnectPage = lazyWithRetry(() => import("@/features/connect/ConnectPage"));
const AttendancePage = lazyWithRetry(() => import("@/features/attendance/AttendancePage"));
const AttendanceQrPage = lazyWithRetry(() => import("@/features/attendance/AttendanceQrPage"));
const ShiftsPage = lazyWithRetry(() => import("@/features/shifts/ShiftsPage"));
const RosterPage = lazyWithRetry(() => import("@/features/roster/RosterPage"));
const MyRosterPage = lazyWithRetry(() => import("@/features/roster/MyRosterPage"));
const ChangePasswordPage = lazyWithRetry(() => import("@/features/auth/ChangePasswordPage"));
const DailyRecordDetailPage = lazyWithRetry(() => import("@/features/daily-records/DailyRecordDetailPage"));
const DailyRecordsPage = lazyWithRetry(() => import("@/features/daily-records/DailyRecordsPage"));
const DashboardPage = lazyWithRetry(() => import("@/features/dashboard/DashboardPage"));
const DoctorQueuePage = lazyWithRetry(() => import("@/features/queue/DoctorQueuePage"));
const ExpensesPage = lazyWithRetry(() => import("@/features/expenses/ExpensesPage"));
const IncomePage = lazyWithRetry(() => import("@/features/income/IncomePage"));
const InvoicesPage = lazyWithRetry(() => import("@/features/invoices/InvoicesPage"));
const IpdPage = lazyWithRetry(() => import("@/features/ipd/IpdPage"));
const LabIntakePage = lazyWithRetry(() => import("@/features/labs/LabIntakePage"));
const LabProfilesPage = lazyWithRetry(() => import("@/features/labs/LabProfilesPage"));
const LabsPage = lazyWithRetry(() => import("@/features/labs/LabsPage"));
const LabTestsPage = lazyWithRetry(() => import("@/features/labs/LabTestsPage"));
const OrderLabTestsPage = lazyWithRetry(() => import("@/features/labs/OrderLabTestsPage"));
const ExternalDispatchesPage = lazyWithRetry(() => import("@/features/vials/ExternalDispatchesPage"));
const LoginPage = lazyWithRetry(() => import("@/features/auth/LoginPage"));
const OwnerPage = lazyWithRetry(() => import("@/features/owner/OwnerPage"));
const PatientDetailPage = lazyWithRetry(() => import("@/features/patients/PatientDetailPage"));
const PatientsPage = lazyWithRetry(() => import("@/features/patients/PatientsPage"));
const PaymentsPage = lazyWithRetry(() => import("@/features/payments/PaymentsPage"));
const PayrollPage = lazyWithRetry(() => import("@/features/payroll/PayrollPage"));
const PharmacyPage = lazyWithRetry(() => import("@/features/pharmacy/PharmacyPage"));
const TrolleyPage = lazyWithRetry(() => import("@/features/pharmacy/trolley/TrolleyPage"));
const BloodBankPage = lazyWithRetry(() => import("@/features/bloodbank/BloodBankPage"));
const OtPage = lazyWithRetry(() => import("@/features/ot/OtPage"));
const TasksPage = lazyWithRetry(() => import("@/features/tasks/TasksPage"));
const ChatPage = lazyWithRetry(() => import("@/features/chat/ChatPage"));
const SurgeryDetailPage = lazyWithRetry(() => import("@/features/ot/SurgeryDetailPage"));
const NightPharmacyPage = lazyWithRetry(() => import("@/features/pharmacy/night/NightPharmacyPage"));
const NightCyclesPage = lazyWithRetry(() => import("@/features/pharmacy/night/NightCyclesPage"));
const TrolleyActivityPage = lazyWithRetry(
  () => import("@/features/pharmacy/trolley/TrolleyActivityPage"),
);
const PrintApprovalsPage = lazyWithRetry(() => import("@/features/print-requests/PrintApprovalsPage"));
const PrintInboxPage = lazyWithRetry(() => import("@/features/print-requests/PrintInboxPage"));
const PdfTemplateEditorPage = lazyWithRetry(
  () => import("@/features/settings/PdfTemplateEditorPage"),
);
const TemplateStudioListPage = lazyWithRetry(
  () => import("@/features/settings/TemplateStudioListPage"),
);
const QueueDisplayPage = lazyWithRetry(() => import("@/features/queue/QueueDisplayPage"));
const QueuePage = lazyWithRetry(() => import("@/features/queue/QueuePage"));
const ReportsPage = lazyWithRetry(() => import("@/features/reports/ReportsPage"));
const EarningsPage = lazyWithRetry(() => import("@/features/earnings/EarningsPage"));
const SettingsPage = lazyWithRetry(() => import("@/features/settings/SettingsPage"));
const SetupPage = lazyWithRetry(() => import("@/features/auth/SetupPage"));
const VisitDetailPage = lazyWithRetry(() => import("@/features/visits/VisitDetailPage"));
const VisitsPage = lazyWithRetry(() => import("@/features/visits/VisitsPage"));

const withSuspense = (element: ReactNode) => (
  <Suspense fallback={<RouteSkeleton />}>{element}</Suspense>
);

export const router = createBrowserRouter([
  {
    element: <RootLayout />,
    errorElement: <RouteError />,
    children: [
      {
        path: "/setup",
        element: withSuspense(<SetupPage />),
        errorElement: <RouteError />,
      },
      {
        path: "/connect",
        element: withSuspense(<ConnectPage />),
        errorElement: <RouteError />,
      },
      {
        path: "/login",
        element: withSuspense(<LoginPage />),
        errorElement: <RouteError />,
      },
      {
        path: "/queue-display",
        element: withSuspense(<QueueDisplayPage />),
        errorElement: <RouteError />,
      },
      {
        element: <RequireAuth />,
        errorElement: <RouteError />,
        children: [
          { path: "/change-password", element: withSuspense(<ChangePasswordPage />) },
          {
            // The attendance station: no sidebar and no shift gate.
            path: "/attendance-qr",
            element: <RoleGate>{withSuspense(<AttendanceQrPage />)}</RoleGate>,
          },
          // Outside the role gate: "/" is a clinical path, but every role lands on /home.
          { path: "/", element: <Navigate to="/home" replace /> },
          {
            element: (
              <RoleGate>
                <MainLayout />
              </RoleGate>
            ),
            children: [
              { path: "home", element: <HomePage /> },
              { path: "patients", element: <PatientsPage /> },
              { path: "patients/:id/:tab?", element: <PatientDetailPage /> },
              { path: "labs", element: <LabsPage /> },
              { path: "labs/intake", element: <LabIntakePage /> },
              { path: "labs/order", element: <OrderLabTestsPage /> },
              { path: "labs/tests", element: <LabTestsPage /> },
              { path: "labs/profiles", element: <LabProfilesPage /> },
              { path: "labs/dispatches", element: <ExternalDispatchesPage /> },
              { path: "lab/print-approvals", element: <PrintApprovalsPage /> },
              { path: "print-inbox", element: <PrintInboxPage /> },
              { path: "attendance", element: <AttendancePage /> },
              { path: "shifts", element: <ShiftsPage /> },
              { path: "roster", element: <RosterPage /> },
              { path: "my-roster", element: <MyRosterPage /> },
              { path: "owner", element: <OwnerPage /> },
              { path: "ipd", element: <IpdPage /> },
              { path: "pharmacy", element: <PharmacyPage /> },
              { path: "pharmacy/trolley", element: <TrolleyPage /> },
              { path: "blood-bank/:tab?", element: <BloodBankPage /> },
              { path: "ot/surgery/:id", element: <SurgeryDetailPage /> },
              { path: "ot/:tab?", element: <OtPage /> },
              { path: "tasks", element: <TasksPage /> },
              { path: "chat", element: <ChatPage /> },
              { path: "pharmacy/trolley/activity", element: <TrolleyActivityPage /> },
              { path: "pharmacy/night", element: <NightPharmacyPage /> },
              { path: "pharmacy/night/cycles", element: <NightCyclesPage /> },
              { path: "invoices", element: <InvoicesPage /> },
              { path: "payments", element: <PaymentsPage /> },
              { path: "dashboard", element: <DashboardPage /> },
              { path: "visits", element: <VisitsPage /> },
              { path: "visits/:id", element: <VisitDetailPage /> },
              { path: "daily-records", element: <DailyRecordsPage /> },
              { path: "daily-records/:date", element: <DailyRecordDetailPage /> },
              { path: "reports", element: <ReportsPage /> },
              { path: "earnings", element: <EarningsPage /> },
              { path: "expenses", element: <ExpensesPage /> },
              { path: "income", element: <IncomePage /> },
              { path: "payroll", element: <PayrollPage /> },
              { path: "settings", element: <Navigate to="/settings/hospital" replace /> },
              { path: "settings/:tab", element: <SettingsPage /> },
              { path: "queue", element: <QueuePage /> },
              { path: "doctor/queue", element: <DoctorQueuePage /> },
              { path: "settings/templates", element: withSuspense(<TemplateStudioListPage />) },
              { path: "settings/templates/:id", element: withSuspense(<PdfTemplateEditorPage />) },
            ],
          },
        ],
      },
    ],
  },
]);
