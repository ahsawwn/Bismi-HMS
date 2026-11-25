import { createBrowserRouter, Navigate } from "react-router-dom";

import DashboardPage from "@/features/dashboard/DashboardPage";
import DoctorsPage from "@/features/doctors/DoctorsPage";
import ExpensesPage from "@/features/expenses/ExpensesPage";
import IncomePage from "@/features/income/IncomePage";
import RecordsPage from "@/features/records/RecordsPage";
import ReportsPage from "@/features/reports/ReportsPage";
import { MainLayout } from "./layouts/MainLayout";

export const router = createBrowserRouter([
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
    ],
  },
]);
