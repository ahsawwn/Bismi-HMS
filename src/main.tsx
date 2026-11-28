import "@fontsource-variable/geist";
import "@fontsource-variable/geist-mono";

import React from "react";
import ReactDOM from "react-dom/client";
import App from "@/app/App";
import { registerServiceWorker } from "@/shared/lib/pwa";
import "@/styles/globals.css";

registerServiceWorker();

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
