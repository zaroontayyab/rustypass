import React, { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";

function Popup() {
  const [status, setStatus] = useState<any>(null);
  const [entries, setEntries] = useState<any[]>([]);
  useEffect(() => {
    let alive = true;
    const fetchStatus = () => {
      (globalThis as any).browser.runtime.sendMessage({ type: "GET_STATUS" }).then((s: any) => {
        if (!alive) return;
        setStatus(s);
        if (s?.success && s.data?.unlocked) {
          (globalThis as any).browser.runtime.sendMessage({ type: "LIST_ENTRIES" }).then((r: any) => {
            if (alive && r?.success) setEntries(r.data?.items || []);
          }).catch(() => { if (alive) setEntries([]); });
        } else {
          setEntries([]);
        }
      }).catch((e: any) => {
        if (alive) { setStatus({ success: false, error: String(e) }); setEntries([]); }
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
  const unlocked = !!status?.success && !!status.data?.unlocked;
  return (
    <div style={{ width: 320, padding: 16, background: "#121212", color: "#F5F5F5", fontFamily: "Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif", fontSize: 14, lineHeight: 1.5 }}>
      <div style={{ display: "flex", alignItems: "center", gap: 10, marginBottom: 12, paddingBottom: 12, borderBottom: "1px solid rgba(42, 42, 42, 0.6)" }}>
        <img src="icons/icon48.png" alt="RustyPass" style={{ width: 24, height: 24, borderRadius: 4 }} />
        <span style={{ color: "#E87932", fontWeight: 700, fontSize: 18, letterSpacing: "-0.5px" }}>RustyPass</span>
      </div>
      <div style={{ background: "#1B1B1B", borderRadius: 6, padding: 12, marginBottom: entries.length ? 10 : 0 }}>
        <div style={{ display: "flex", justifyContent: "space-between", marginBottom: 8 }}>
          <span style={{ color: "#A0A0A0", fontSize: 12, textTransform: "uppercase", letterSpacing: "1.2px", fontWeight: 600 }}>Status</span>
          <span style={{ color: unlocked ? "#27ae60" : isDisconnected ? "#c0392b" : "#A0A0A0", fontWeight: 600 }}>
            {status?.success ? (unlocked ? "Unlocked" : "Locked") : "Disconnected"}
          </span>
        </div>
        <div style={{ display: "flex", justifyContent: "space-between" }}>
          <span style={{ color: "#A0A0A0", fontSize: 12, textTransform: "uppercase", letterSpacing: "1.2px", fontWeight: 600 }}>Entries</span>
          <span style={{ fontWeight: 600 }}>{status?.data?.entry_count ?? 0}</span>
        </div>
      </div>
      {unlocked && entries.length > 0 && (
        <div style={{ background: "#1B1B1B", borderRadius: 6, padding: 8, maxHeight: 220, overflowY: "auto" }}>
          {entries.map((e) => (
            <div key={e.id} style={{ padding: "8px 6px", borderBottom: "1px solid rgba(42, 42, 42, 0.6)" }}>
              <div style={{ fontWeight: 600, color: "#F5F5F5" }}>{e.title}</div>
              {e.username && <div style={{ fontSize: 12, color: "#A0A0A0" }}>User: {e.username}</div>}
              {e.password && <div style={{ fontSize: 12, color: "#A0A0A0" }}>Pass: {e.password}</div>}
              {e.url && <div style={{ fontSize: 12, color: "#A0A0A0" }}>{e.url}</div>}
              {e.notes && <div style={{ fontSize: 12, color: "#A0A0A0" }}>Notes: {e.notes}</div>}
            </div>
          ))}
        </div>
      )}
      {isDisconnected && (
        <div style={{ marginTop: 10, color: "#c0392b", fontSize: 12 }}>
          {errorDetail}
        </div>
      )}
    </div>
  );
}

const root = createRoot(document.getElementById("root")!);
root.render(<Popup />);
