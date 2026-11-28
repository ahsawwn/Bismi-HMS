import { createBrowserRouter } from "react-router-dom";

import ChangePasswordPage from "@/features/auth/ChangePasswordPage";
import LoginPage from "@/features/auth/LoginPage";
import { RequireAuth } from "@/features/auth/components/RequireAuth";
import { RoleGate } from "@/features/auth/components/RoleGate";
import SetupPage from "@/features/auth/SetupPage";
import DailyRecordDetailPage from "@/features/daily-records/DailyRecordDetailPage";
import DailyRecordsPage from "@/features/daily-records/DailyRecordsPage";
import DashboardPage from "@/features/dashboard/DashboardPage";
import DoctorsPage from "@/features/doctors/DoctorsPage";
import ExpensesPage from "@/features/expenses/ExpensesPage";
import IncomePage from "@/features/income/IncomePage";
import InvoicesPage from "@/features/invoices/InvoicesPage";
import IpdPage from "@/features/ipd/IpdPage";
import LabsPage from "@/features/labs/LabsPage";
import PrintApprovalsPage from "@/features/print-requests/PrintApprovalsPage";
import PrintInboxPage from "@/features/print-requests/PrintInboxPage";
import OwnerPage from "@/features/owner/OwnerPage";
import PatientDetailPage from "@/features/patients/PatientDetailPage";
import PatientsPage from "@/features/patients/PatientsPage";
import PayrollPage from "@/features/payroll/PayrollPage";
import PharmacyPage from "@/features/pharmacy/PharmacyPage";
import DoctorQueuePage from "@/features/queue/DoctorQueuePage";
import QueueDisplayPage from "@/features/queue/QueueDisplayPage";
import QueuePage from "@/features/queue/QueuePage";
import ReportsPage from "@/features/reports/ReportsPage";
import SettingsPage from "@/features/settings/SettingsPage";
import StaffPage from "@/features/staff/StaffPage";
import UsersPage from "@/features/users/UsersPage";
import VisitDetailPage from "@/features/visits/VisitDetailPage";
import VisitsPage from "@/features/visits/VisitsPage";
import { MainLayout } from "./layouts/MainLayout";

export const router = createBrowserRouter([
  { path: "/setup", element: <SetupPage /> },
  { path: "/login", element: <LoginPage /> },
  { path: "/queue-display", element: <QueueDisplayPage /> },
  {
    element: <RequireAuth />,
    children: [
      { path: "/change-password", element: <ChangePasswordPage /> },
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
        ],
      },
    ],
  },
]);
