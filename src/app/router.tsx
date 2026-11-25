import { createBrowserRouter, Navigate } from "react-router-dom";

import ChangePasswordPage from "@/features/auth/ChangePasswordPage";
import LoginPage from "@/features/auth/LoginPage";
import { RequireAuth } from "@/features/auth/components/RequireAuth";
import SetupPage from "@/features/auth/SetupPage";
import DashboardPage from "@/features/dashboard/DashboardPage";
import DoctorsPage from "@/features/doctors/DoctorsPage";
import ExpensesPage from "@/features/expenses/ExpensesPage";
import IncomePage from "@/features/income/IncomePage";
import RecordsPage from "@/features/records/RecordsPage";
import ReportsPage from "@/features/reports/ReportsPage";
import UsersPage from "@/features/users/UsersPage";
import { MainLayout } from "./layouts/MainLayout";

export const router = createBrowserRouter([
  { path: "/setup", element: <SetupPage /> },
  { path: "/login", element: <LoginPage /> },
  {
    element: <RequireAuth />,
    children: [
      { path: "/change-password", element: <ChangePasswordPage /> },
      {
        path: "/",
        element: <MainLayout />,
        children: [
          { index: true, element: <Navigate to="/expenses" replace /> },
          { path: "dashboard", element: <DashboardPage /> },
          { path: "income", element: <IncomePage /> },
          { path: "expenses", element: <ExpensesPage /> },
          { path: "records", element: <RecordsPage /> },
          { path: "reports", element: <ReportsPage /> },
          { path: "settings/doctors", element: <DoctorsPage /> },
          { path: "settings/users", element: <UsersPage /> },
        ],
      },
    ],
  },
]);
