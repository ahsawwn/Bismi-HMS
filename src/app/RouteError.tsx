import { TriangleAlert } from "lucide-react";
import { isRouteErrorResponse, useRouteError } from "react-router-dom";

import { EmptyState } from "@/shared/components/layout/EmptyState";

function errorText(error: unknown): string {
  if (isRouteErrorResponse(error)) {
    return `${error.status} ${error.statusText}`;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return "An unexpected error occurred while loading this page.";
}

export default function RouteError() {
  const error = useRouteError();

  return (
    <div className="flex min-h-screen items-center justify-center p-6">
      <EmptyState
        icon={TriangleAlert}
        title="This page could not be loaded"
        description={errorText(error)}
        actionLabel="Reload page"
        onAction={() => window.location.reload()}
        className="max-w-xl"
      />
    </div>
  );
}
