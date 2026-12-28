import React, { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";

function Popup() {
  const [status, setStatus] = useState<any>(null);
  useEffect(() => {
    let alive = true;
    const fetchStatus = () => {
      (globalThis as any).browser.runtime.sendMessage({ type: "GET_STATUS" }).then((s: any) => {
        if (alive) setStatus(s);
      }).catch((e: any) => {
        if (alive) setStatus({ success: false, error: String(e) });
      });
    };
    fetchStatus();
    const timer = setInterval(fetchStatus, 200);
    const onFocus = () => fetchStatus();
    window.addEventListener("focus", onFocus);
    document.addEventListener("visibilitychange", onFocus);
    return () => {
      alive = false;
      clearInterval(timer);
      window.removeEventListener("focus", onFocus);
      document.removeEventListener("visibilitychange", onFocus);
    };
  }, []);
  const isDisconnected = status && !status.success;
  const errorDetail = isDisconnected ? (status.error || "Native messaging host not found or not registered") : "";
  return (
    <div style={{ width: 320, padding: 16, background: "#0a0a0a", color: "#f5f5f5", fontFamily: "sans-serif" }}>
      <h2 style={{ color: "#facc15", margin: "0 0 8px" }}>RustyPass</h2>
      <div>Status: {status?.success ? (status.data?.unlocked ? "Unlocked" : "Locked") : "Disconnected"}</div>
      <div>Entries: {status?.data?.entry_count ?? 0}</div>
      {isDisconnected && (
        <div style={{ marginTop: 8, color: "#f87171", fontSize: 12 }}>
          {errorDetail}
        </div>
      )}
    </div>
  );
}

const root = createRoot(document.getElementById("root")!);
root.render(<Popup />);
