import "@fontsource-variable/geist";
import "@fontsource-variable/geist-mono";

import React from "react";
import ReactDOM from "react-dom/client";
import App from "@/app/App";
import { registerServiceWorker } from "@/shared/lib/pwa";
import "@/styles/globals.css";

registerServiceWorker();

// Warm the login chunk so the first unauthenticated paint is instant.
void import("@/features/auth/LoginPage");

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);

requestAnimationFrame(() => {
  requestAnimationFrame(() => {
    const splash = document.getElementById("boot-splash");
    if (!splash) return;
    splash.classList.add("hidden");
    window.setTimeout(() => splash.remove(), 250);
  });
});
