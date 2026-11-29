import { Navigate, useNavigate } from "react-router-dom";

import { requiresServerUrl } from "@/shared/lib/platform";
import { ConnectToServerScreen } from "./components/ConnectToServerScreen";

/**
 * `/connect` — the Android "Change server" target once a server is saved.
 * Desktop and browsers keep the Settings LAN-connection dialog instead.
 */
export default function ConnectPage() {
  const navigate = useNavigate();
  if (!requiresServerUrl()) return <Navigate to="/" replace />;
  return <ConnectToServerScreen onConnected={() => navigate("/login", { replace: true })} />;
}
