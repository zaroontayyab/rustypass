import React, { useEffect, useState, useCallback, useRef } from "react";
import { createRoot } from "react-dom/client";
import { sendRequest, newId } from "../lib/nativeMessaging";

type View = "unlock" | "entries" | "entry" | "settings";

type Entry = {
  id: string;
  entry_type: string;
  title: string;
  username?: string | null;
  url?: string | null;
  email?: string | null;
  notes?: string | null;
  password?: string | null;
  folder_id?: string | null;
  tags: string[];
  favorite: boolean;
  created_at: string;
  updated_at: string;
  [key: string]: any;
};

type Folder = { id: string; name: string; parent_id?: string | null; created_at: string };
type Tag = { id: string; name: string; color?: string | null; created_at: string };

async function callNative(type: string, payload?: any) {
  return sendRequest({ version: 1, id: newId(), type, payload });
}

function typeColor(et: string) {
  switch (et) {
    case "Login": return "#3b82f6";
    case "SecureNote": return "#8b5cf6";
    case "CreditCard":
    case "DebitCard": return "#ef4444";
    case "Identity": return "#10b981";
    case "Wifi": return "#f59e0b";
    case "SshKey": return "#6366f1";
    case "SoftwareLicense": return "#ec4899";
    default: return "#6b7280";
  }
}

const ICONS = {
  lock: `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>`,
  unlock: `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 5 5h4"/></svg>`,
  entries: `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="8.5" cy="7" r="4"/><line x1="18" y1="8" x2="23" y2="8"/><line x1="18" y1="14" x2="23" y2="14"/></svg>`,
  settings: `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2v-.5A1.65 1.65 0 0 0 4 16.5c0-.63-.2-1.21.33-1.82l.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33h.5a1.65 1.65 0 0 0 1.51-1h4a1.65 1.65 0 0 0 1 1v.5"/></svg>`,
  search: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="M21 21l-4.3-4.3"/></svg>`,
  folder: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 2h0a2 2 0 0 1 2 2z"/></svg>`,
  tag: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20.59 13.41l-7.17 7.17a2 2 0 0 1-2.83 0L2 12l1.41-1.41a2 2 0 0 1 2.83 0L6.5 10.59l7.17-7.17a2 2 0 0 1 2.83 0l4.59 4.59a2 2 0 0 1 0 2.82z"/><line x1="7" y1="7" x2="7.5" y2="7.5"/></svg>`,
  star: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>`,
  copy: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2" ry="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>`,
  show: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg>`,
  hide: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17.94 18.34c-4-3-4-9 0-12s9-3 12 0"/><circle cx="12" cy="12" r="3"/><path d="M2 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/></svg>`,
  chevronRight: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>`,
  delete: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/></svg>`,
  close: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>`,
  eyeOpen: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg>`,
  eyeClosed: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17.94 18.34c-4-3-4-9 0-12s9-3 12 0"/><circle cx="12" cy="12" r="3"/><path d="M2 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/></svg>`,
};

type Theme = "dark" | "light" | "system";

function getThemeColors(theme: Theme, accent: string) {
  const isDark = theme === "dark" || (theme === "system" && typeof window !== "undefined" && window.matchMedia("(prefers-color-scheme: dark)").matches);
  if (isDark) {
    return {
      bg: "#0f0f0f",
      card: "#1a1a1a",
      text: "#e8e8e8",
      muted: "#a0a0a0",
      border: "#333333",
      inputBg: "#242424",
      overlay: "rgba(0,0,0,0.7)",
      accent,
    };
  }
  return {
    bg: "#f5f5f5",
    card: "#ffffff",
    text: "#1a1a1a",
    muted: "#666666",
    border: "#e0e0e0",
    inputBg: "#ffffff",
    overlay: "rgba(0,0,0,0.5)",
    accent,
  };
}

function Popup() {
  const [view, setView] = useState<View>("unlock");
  const [status, setStatus] = useState<any>(null);
  const [entries, setEntries] = useState<Entry[]>([]);
  const [folders, setFolders] = useState<Folder[]>([]);
  const [tags, setTags] = useState<Tag[]>([]);
  const [selectedEntry, setSelectedEntry] = useState<Entry | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [activeTab, setActiveTab] = useState<"all" | "folders" | "tags" | "favorites">("all");
  const [activeCategory, setActiveCategory] = useState<string | null>(null);
  const [unlockName, setUnlockName] = useState("");
  const [unlockPassword, setUnlockPassword] = useState("");
  const [settings, setSettings] = useState<any>(null);
  const [showPassword, setShowPassword] = useState(false);
  const [editingPassword, setEditingPassword] = useState(false);
  const [editPwValue, setEditPwValue] = useState("");
  const [pinLock, setPinLock] = useState(false);
  const [autofill, setAutofill] = useState(false);
  const [autoLockMinutes, setAutoLockMinutes] = useState<number | null>(null);
  const [loading, setLoading] = useState(false);
  const [fetching, setFetching] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [viewFade, setViewFade] = useState("in");
  const manualNavRef = useRef(false);

  const themeColors = settings
    ? getThemeColors(settings.theme || "dark", settings.accent_color || "#E87932")
    : getThemeColors("dark", "#E87932");

  const C = themeColors;
  const isDark = C.bg === "#0f0f0f";

  const fetchStatus = useCallback(async () => {
    if (fetching) return;
    setFetching(true);
    try {
      const res: any = await callNative("GET_STATUS");
      setStatus(res);
      // Never auto-navigate away unless we're on the unlock screen
      if (manualNavRef.current || view !== "unlock") {
        setLoading(false);
        setFetching(false);
        return;
      }
      const isUnlocked = res?.success && res.data?.unlocked;
      if (isUnlocked) {
        await loadData();
        setView("entries");
      } else {
        setView("unlock");
      }
    } catch (e: any) {
      setStatus({ success: false, error: String(e) });
      if (!manualNavRef.current && view === "unlock") setView("unlock");
    } finally {
      setLoading(false);
      setFetching(false);
    }
  }, [fetching, view]);

  const loadData = useCallback(async () => {
    try {
      const [eRes, fRes, tRes, sRes] = await Promise.all([
        callNative("LIST_ENTRIES"),
        callNative("LIST_FOLDERS"),
        callNative("LIST_TAGS"),
        callNative("GET_SETTINGS"),
      ]);
      if (eRes?.success) setEntries(eRes.data?.items || []);
      if (fRes?.success) setFolders(fRes.data?.folders || []);
      if (tRes?.success) setTags(tRes.data?.tags || []);
      if (sRes?.success) {
        setSettings(sRes.data?.settings || null);
        const st = sRes.data?.settings || {};
        setPinLock(!!st.lock_on_windows_lock);
        setAutofill(!!st.lock_on_minimize);
        setAutoLockMinutes(st.auto_lock_minutes ?? null);
      }
    } catch (e: any) {
      setError(String(e));
    }
  }, []);

  useEffect(() => {
    setViewFade("in");
    const timer = setInterval(fetchStatus, 2000);
    fetchStatus();
    return () => clearInterval(timer);
  }, [fetchStatus]);

  useEffect(() => {
    setViewFade("out");
    const t = setTimeout(() => setViewFade("in"), 150);
    return () => clearTimeout(t);
  }, [view]);

  const filteredEntries = entries.filter((e) => {
    const q = searchQuery.toLowerCase();
    const matchesQuery = !q || e.title.toLowerCase().includes(q) || (e.username && e.username.toLowerCase().includes(q)) || (e.url && e.url.toLowerCase().includes(q));
    if (activeTab === "favorites") return matchesQuery && e.favorite;
    if (activeTab === "folders" && activeCategory) return matchesQuery && e.folder_id === activeCategory;
    if (activeTab === "tags" && activeCategory) return matchesQuery && e.tags.includes(activeCategory);
    return matchesQuery;
  });

  const handleUnlock = async () => {
    try {
      setLoading(true);
      setError(null);
      const res: any = await callNative("UNLOCK_VAULT", { name: unlockName, password: unlockPassword });
      if (res?.success) {
        manualNavRef.current = false;
        setUnlockPassword("");
        await loadData();
        setView("entries");
      } else {
        setError(res?.error || "Unlock failed");
      }
    } catch (e: any) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  const handleLock = async () => {
    try {
      manualNavRef.current = false;
      await callNative("LOCK_VAULT");
      setStatus({ success: false });
      setEntries([]);
      setView("unlock");
    } catch (e: any) {
      setError(String(e));
    }
  };

  const handleDeleteVault = async () => {
    if (!window.confirm("Are you sure you want to delete this vault? This cannot be undone.")) return;
    const meta = settings;
    const name = meta?.name || unlockName;
    try {
      setLoading(true);
      const res: any = await callNative("DELETE_VAULT", { name });
      if (res?.success) {
        setStatus({ success: false });
        setEntries([]);
        setView("unlock");
      } else {
        setError(res?.error || "Delete failed");
      }
    } catch (e: any) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  const handleUpdateSettings = async (updates: any) => {
    try {
      const st = { ...settings, ...updates };
      await callNative("UPDATE_SETTINGS", { settings: st });
      setSettings(st);
      if (updates.lock_on_windows_lock !== undefined) setPinLock(!!updates.lock_on_windows_lock);
      if (updates.lock_on_minimize !== undefined) setAutofill(!!updates.lock_on_minimize);
      if (updates.auto_lock_minutes !== undefined) setAutoLockMinutes(updates.auto_lock_minutes);
    } catch (e: any) {
      setError(String(e));
    }
  };

  const copyToClipboard = async (text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setError(null);
    } catch (e: any) {
      setError("Failed to copy");
    }
  };

  const typeIconLetter = (et: string) => {
    switch (et) {
      case "Login": return "L";
      case "SecureNote": return "N";
      case "CreditCard":
      case "DebitCard": return "C";
      case "Identity": return "I";
      case "Wifi": return "W";
      case "SshKey": return "S";
      case "SoftwareLicense": return "S";
      default: return "E";
    }
  };

  const renderEntryRow = (e: Entry) => {
    return (
      <div
        key={e.id}
        onClick={async () => {
          manualNavRef.current = true;
          try {
            const res: any = await callNative("GET_CREDENTIAL", { id: e.id });
            if (res?.success && res.data) {
              setSelectedEntry({ ...e, ...res.data, password: res.data.password ?? e.password });
            } else {
              setSelectedEntry(e);
            }
          } catch {
            setSelectedEntry(e);
          }
          setView("entry");
        }}
        style={{
          background: C.card, border: `1px solid ${C.border}`, borderRadius: 8, padding: 10, marginBottom: 8,
          cursor: "pointer", display: "flex", alignItems: "center", gap: 10,
          transition: "all 0.2s ease",
        }}
      >
        <div style={{
          width: 32, height: 32, borderRadius: 6, background: typeColor(e.entry_type),
          color: "#fff", display: "flex", alignItems: "center", justifyContent: "center",
          fontWeight: 700, fontSize: 14, flexShrink: 0,
        }}>
          {typeIconLetter(e.entry_type)}
        </div>
        <div style={{ flex: 1, minWidth: 0 }}>
          <div style={{ fontWeight: 600, color: C.text, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{e.title}</div>
          <div style={{ color: C.muted, fontSize: 11, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{e.username || e.url || ""}</div>
        </div>
        {e.favorite && <span style={{ color: C.accent, fontSize: 14 }}>{ICP("star")}</span>}
      </div>
    );
  };

  const ICP = (name: keyof typeof ICONS) => {
    const svg = ICONS[name];
    return (
      <span
        dangerouslySetInnerHTML={{ __html: svg }}
        style={{ display: "inline-block", verticalAlign: "middle" }}
      />
    );
  };

  const renderEntryDetail = () => {
    if (!selectedEntry) return null;
    const e = selectedEntry;
    const pwVisible = showPassword;
    return (
      <div
        style={{
          position: "fixed", inset: 0, background: C.overlay, zIndex: 50,
          display: "flex", alignItems: "center", justifyContent: "center",
          animation: "fadeIn 0.2s ease",
        }}
      >
        <div style={{
          background: C.card, border: `1px solid ${C.border}`, borderRadius: 12,
          width: "min(92vw, 520px)", maxHeight: "85vh", overflow: "hidden", display: "flex", flexDirection: "column",
          animation: "slideUp 0.25s ease",
        }}>
          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", padding: 16, borderBottom: `1px solid ${C.border}` }}>
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <div style={{
                width: 36, height: 36, borderRadius: 8, background: typeColor(e.entry_type),
                color: "#fff", display: "flex", alignItems: "center", justifyContent: "center",
                fontWeight: 700, fontSize: 16,
              }}>
                {typeIconLetter(e.entry_type)}
              </div>
              <div>
                <div style={{ fontWeight: 700, fontSize: 18, color: C.text }}>{e.title}</div>
                <div style={{ color: C.muted, fontSize: 12 }}>{e.entry_type}</div>
              </div>
            </div>
            <button onClick={() => { setSelectedEntry(null); setView("entries"); }} style={{
              background: "transparent", border: `1px solid ${C.border}`, color: C.text, borderRadius: 6,
              padding: "6px 12px", cursor: "pointer", fontSize: 14,
            }}>
              {ICP("close")}
            </button>
          </div>
          <div style={{ padding: 16, display: "grid", gridTemplateColumns: "1fr", gap: 14, maxHeight: "60vh", overflowY: "auto" }}>
            {e.username && (
              <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                <div style={{ fontSize: 11, color: C.muted, textTransform: "uppercase", letterSpacing: "0.5px" }}>Username</div>
                <div style={{ background: C.inputBg, border: `1px solid ${C.border}`, borderRadius: 6, padding: 10, display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                  <span style={{ color: C.text }}>{e.username}</span>
                  <button onClick={() => copyToClipboard(e.username || "")} style={{ background: "transparent", border: "none", color: C.accent, cursor: "pointer", fontSize: 12 }}>{ICP("copy")}</button>
                </div>
              </div>
            )}
            {e.password !== undefined && (
               <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                <div style={{ fontSize: 11, color: C.muted, textTransform: "uppercase", letterSpacing: "0.5px" }}>Password</div>
                {editingPassword ? (
                  <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
                    <input value={editPwValue} onChange={(e) => setEditPwValue(e.target.value)} style={{ flex: 1, background: C.inputBg, border: `1px solid ${C.border}`, borderRadius: 6, color: C.text, padding: "8px 10px", fontSize: 13, fontFamily: "monospace", outline: "none" }} />
                    <button onClick={async () => {
                      try {
                        const res: any = await callNative("UPDATE_PASSWORD", { id: e.id, password: editPwValue });
                        if (res?.success) { setSelectedEntry({ ...e, password: editPwValue }); setEditingPassword(false); setError(null); }
                        else { setError(res?.error || "Update failed"); }
                      } catch (err: any) { setError(String(err)); }
                    }} style={{ background: C.accent, border: "none", color: "#000", borderRadius: 6, padding: "8px 12px", cursor: "pointer", fontSize: 12, fontWeight: 700 }}>Save</button>
                    <button onClick={() => setEditingPassword(false)} style={{ background: "transparent", border: `1px solid ${C.border}`, color: C.text, borderRadius: 6, padding: "8px 12px", cursor: "pointer", fontSize: 12 }}>Cancel</button>
                  </div>
                ) : (
                  <div style={{ background: C.inputBg, border: `1px solid ${C.border}`, borderRadius: 6, padding: 10, display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                    <span style={{ color: C.text, fontFamily: "monospace" }}>{pwVisible ? (e.password || "") : "••••••••"}</span>
                    <div style={{ display: "flex", gap: 4 }}>
                      <button onClick={() => setShowPassword(!showPassword)} style={{ background: "transparent", border: "none", color: C.accent, cursor: "pointer", fontSize: 12 }}>{showPassword ? "Hide" : "Show"}</button>
                      <button onClick={() => { setEditPwValue(e.password || ""); setEditingPassword(true); }} style={{ background: "transparent", border: "none", color: C.accent, cursor: "pointer", fontSize: 12 }}>Edit</button>
                      <button onClick={() => copyToClipboard(e.password || "")} style={{ background: "transparent", border: "none", color: C.accent, cursor: "pointer", fontSize: 12 }}>{ICP("copy")}</button>
                    </div>
                  </div>
                )}
              </div>
            )}
            {e.url && (
              <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                <div style={{ fontSize: 11, color: C.muted, textTransform: "uppercase", letterSpacing: "0.5px" }}>URL</div>
                <div style={{ background: C.inputBg, border: `1px solid ${C.border}`, borderRadius: 6, padding: 10, display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                  <span style={{ color: C.text }}>{e.url}</span>
                  <button onClick={() => copyToClipboard(e.url || "")} style={{ background: "transparent", border: "none", color: C.accent, cursor: "pointer", fontSize: 12 }}>{ICP("copy")}</button>
                </div>
              </div>
            )}
            {e.email && (
              <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                <div style={{ fontSize: 11, color: C.muted, textTransform: "uppercase", letterSpacing: "0.5px" }}>Email</div>
                <div style={{ background: C.inputBg, border: `1px solid ${C.border}`, borderRadius: 6, padding: 10, display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                  <span style={{ color: C.text }}>{e.email}</span>
                  <button onClick={() => copyToClipboard(e.email || "")} style={{ background: "transparent", border: "none", color: C.accent, cursor: "pointer", fontSize: 12 }}>{ICP("copy")}</button>
                </div>
              </div>
            )}
            {e.notes && (
              <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                <div style={{ fontSize: 11, color: C.muted, textTransform: "uppercase", letterSpacing: "0.5px" }}>Notes</div>
                <div style={{ background: C.inputBg, border: `1px solid ${C.border}`, borderRadius: 6, padding: 10, color: C.text, fontSize: 13 }}>{e.notes}</div>
              </div>
            )}
            {e.tags && e.tags.length > 0 && (
              <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                <div style={{ fontSize: 11, color: C.muted, textTransform: "uppercase", letterSpacing: "0.5px" }}>Tags</div>
                <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                  {e.tags.map((tag: string, i: number) => (
                    <span key={i} style={{ background: isDark ? "#333" : "#e8e8e8", color: C.accent, border: `1px solid ${C.accent}33`, borderRadius: 4, padding: "2px 8px", fontSize: 11 }}>{tag}</span>
                  ))}
                </div>
              </div>
            )}
            <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
              <div style={{ fontSize: 11, color: C.muted, textTransform: "uppercase", letterSpacing: "0.5px" }}>Metadata</div>
              <div style={{ background: C.inputBg, border: `1px solid ${C.border}`, borderRadius: 6, padding: 10, display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8, fontSize: 11, color: C.muted }}>
                <div>Created</div>
                <div>{new Date(e.created_at).toLocaleDateString()}</div>
                <div>Updated</div>
                <div>{new Date(e.updated_at).toLocaleDateString()}</div>
              </div>
            </div>
          </div>
          <div style={{ padding: 16, borderTop: `1px solid ${C.border}`, display: "flex", justifyContent: "flex-end", gap: 8 }}>
            <button onClick={() => { setSelectedEntry(null); setView("entries"); }} style={{
              background: "transparent", border: `1px solid ${C.border}`, color: C.text, borderRadius: 6,
              padding: "8px 16px", cursor: "pointer", fontSize: 13,
            }}>Done</button>
          </div>
        </div>
      </div>
    );
  };

  const isDisconnected = status && !status.success && status.error;
  const unlocked = !!status?.success && !!status.data?.unlocked;

  return (
    <div style={{
      width: 340, minHeight: 520, background: C.bg, color: C.text,
      fontFamily: "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif",
      display: "flex", flexDirection: "column",
      animation: viewFade === "in" ? "fadeIn 0.3s ease" : "fadeOut 0.3s ease",
    }}>
      <style>{`
        @keyframes fadeIn { from { opacity: 0; } to { opacity: 1; } }
        @keyframes fadeOut { from { opacity: 1; } to { opacity: 0; } }
        @keyframes slideUp { from { transform: translateY(10px); opacity: 0; } to { transform: translateY(0); opacity: 1; } }
      `}</style>

      {view === "unlock" && (
        <div style={{ flex: 1, padding: 24, display: "flex", flexDirection: "column", gap: 16 }}>
          <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
            <div style={{ width: 32, height: 32, borderRadius: 6, display: "flex", alignItems: "center", justifyContent: "center", overflow: "hidden" }}><img src="/icons/icon48.png" alt="RustyPass" style={{ width: 32, height: 32 }} /></div>
            <span style={{ fontWeight: 700, fontSize: 18 }}>RustyPass</span>
          </div>
          <div style={{ color: C.muted, fontSize: 13 }}>{isDisconnected ? `Disconnected: ${status?.error || "Native host not found"}` : "Vault is locked"}</div>
          {error && <div style={{ color: "#c0392b", fontSize: 12, background: isDark ? "#2d1b1b" : "#fdecea", border: `1px solid #c0392b33`, borderRadius: 6, padding: 8 }}>{error}</div>}
          <div style={{ display: "flex", flexDirection: "column", gap: 10, marginTop: 12 }}>
            <div style={{ fontSize: 11, color: C.muted, textTransform: "uppercase", letterSpacing: "0.5px" }}>Vault Name</div>
            <input value={unlockName} onChange={(e) => setUnlockName(e.target.value)} placeholder="Enter vault name" style={{
              background: C.inputBg, border: `1px solid ${C.border}`, borderRadius: 6, color: C.text, padding: "10px 12px", fontSize: 13, outline: "none",
            }} />
            <div style={{ fontSize: 11, color: C.muted, textTransform: "uppercase", letterSpacing: "0.5px" }}>Master Password</div>
            <input value={unlockPassword} onChange={(e) => setUnlockPassword(e.target.value)} type="password" placeholder="Enter master password" style={{
              background: C.inputBg, border: `1px solid ${C.border}`, borderRadius: 6, color: C.text, padding: "10px 12px", fontSize: 13, outline: "none",
            }} />
          </div>
          <button onClick={handleUnlock} disabled={loading || !unlockName || !unlockPassword} style={{
            background: loading || (!unlockName || !unlockPassword) ? "#444" : C.accent,
            border: "none", color: loading || (!unlockName || !unlockPassword) ? "#888" : "#000",
            borderRadius: 6, padding: "10px", fontWeight: 700, fontSize: 14, cursor: loading || (!unlockName || !unlockPassword) ? "not-allowed" : "pointer",
          }}>
            {loading ? "Unlocking..." : "Unlock Vault"}
          </button>
          <div style={{ marginTop: "auto", fontSize: 11, color: C.muted }}>
            Make sure the RustyPass desktop app is running and unlocked.
          </div>
        </div>
      )}

      {view === "entries" && (
        <div style={{ flex: 1, display: "flex", flexDirection: "column" }}>
          <div style={{ padding: 16, borderBottom: `1px solid ${C.border}`, display: "flex", alignItems: "center", justifyContent: "space-between", minHeight: 56 }}>
            <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
              <div style={{ width: 28, height: 28, borderRadius: 5, background: C.accent, color: "#000", display: "flex", alignItems: "center", justifyContent: "center", fontWeight: 700, fontSize: 14 }}>R</div>
              <span style={{ fontWeight: 700, fontSize: 16 }}>RustyPass</span>
            </div>
            <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
              <span style={{ display: "inline-block", width: 8, height: 8, borderRadius: 4, background: unlocked ? "#27ae60" : "#c0392b" }}></span>
              <span style={{ fontSize: 12, color: unlocked ? "#27ae60" : "#c0392b", fontWeight: 600 }}>{unlocked ? "Unlocked" : "Locked"}</span>
              <button onClick={handleLock} style={{
                background: "transparent", border: `1px solid #c0392b33`, color: "#c0392b", borderRadius: 6,
                padding: "4px 10px", fontSize: 11, cursor: "pointer",
              }}>Lock</button>
            </div>
          </div>

          <div style={{ padding: "12px 16px", display: "flex", gap: 8 }}>
            <input value={searchQuery} onChange={(e) => setSearchQuery(e.target.value)} placeholder="Search entries…" style={{
              flex: 1, background: C.inputBg, border: `1px solid ${C.border}`, borderRadius: 6, color: C.text, padding: "8px 12px", fontSize: 13, outline: "none",
            }} />
          </div>

          <div style={{ padding: "0 16", marginLeft: 8, display: "flex", gap: 8, overflowX: "auto", marginBottom: 6, minHeight: 36 }}>
            <button onClick={() => { setActiveTab("all"); setActiveCategory(null); }} style={{
              background: activeTab === "all" ? "#222" : "transparent", border: `1px solid ${activeTab === "all" ? C.accent : C.border}`, borderRadius: 20,
              color: activeTab === "all" ? C.accent : C.muted, padding: "6px 14px", fontSize: 12, fontWeight: 600, cursor: "pointer", whiteSpace: "nowrap",
            }}>All</button>
            <button onClick={() => { setActiveTab("favorites"); setActiveCategory(null); }} style={{
              background: activeTab === "favorites" ? "#222" : "transparent", border: `1px solid ${activeTab === "favorites" ? C.accent : C.border}`, borderRadius: 20,
              color: activeTab === "favorites" ? C.accent : C.muted, padding: "6px 14px", fontSize: 12, fontWeight: 600, cursor: "pointer", whiteSpace: "nowrap",
            }}>{ICP("star")} Favorites</button>
            {folders.map((f) => (
              <button key={f.id} onClick={() => { setActiveTab("folders"); setActiveCategory(f.id); }} style={{
                background: activeTab === "folders" && activeCategory === f.id ? "#222" : "transparent", border: `1px solid ${activeTab === "folders" && activeCategory === f.id ? C.accent : C.border}`, borderRadius: 20,
                color: activeTab === "folders" && activeCategory === f.id ? C.accent : C.muted, padding: "6px 14px", fontSize: 12, fontWeight: 600, cursor: "pointer", whiteSpace: "nowrap",
              }}>{ICP("folder")} {f.name}</button>
            ))}
            {tags.map((t) => (
              <button key={t.id} onClick={() => { setActiveTab("tags"); setActiveCategory(t.id); }} style={{
                background: activeTab === "tags" && activeCategory === t.id ? "#222" : "transparent", border: `1px solid ${activeTab === "tags" && activeCategory === t.id ? C.accent : C.border}`, borderRadius: 20,
                color: activeTab === "tags" && activeCategory === t.id ? C.accent : C.muted, padding: "6px 14px", fontSize: 12, fontWeight: 600, cursor: "pointer", whiteSpace: "nowrap",
              }}>{ICP("tag")} {t.name}</button>
            ))}
          </div>

          <div style={{ flex: 1, overflowY: "auto", padding: "0 16" }}>
            {filteredEntries.length === 0 ? (
              <div style={{ padding: "40px 16px", textAlign: "center", color: C.muted }}>
                <div style={{ fontSize: 24, marginBottom: 8 }}>{searchQuery || activeCategory ? ICP("search") : ICP("entries")}</div>
                <div style={{ fontSize: 13 }}>{searchQuery || activeCategory ? "No matching entries" : "No entries yet"}</div>
                <div style={{ fontSize: 11, color: C.muted, marginTop: 4 }}>Entries are categorised by folders and tags just like the desktop app.</div>
              </div>
            ) : (
              filteredEntries.map(renderEntryRow)
            )}
          </div>

          {error && <div style={{ padding: "8px 16px", color: "#c0392b", fontSize: 12 }}>{error}</div>}
        </div>
      )}

      {view === "entry" && renderEntryDetail()}

      {view === "settings" && (
        <div style={{ flex: 1, overflowY: "auto", padding: 16 }}>
          <div style={{ display: "flex", alignItems: "center", gap: 10, marginBottom: 20 }}>
            <div style={{ width: 28, height: 28, borderRadius: 5, display: "flex", alignItems: "center", justifyContent: "center", overflow: "hidden" }}><img src="/icons/icon48.png" alt="RustyPass" style={{ width: 28, height: 28 }} /></div>
            <span style={{ fontWeight: 700, fontSize: 16 }}>Settings</span>
          </div>

          {error && <div style={{ color: "#c0392b", fontSize: 12, background: isDark ? "#2d1b1b" : "#fdecea", border: `1px solid #c0392b33`, borderRadius: 6, padding: 8, marginBottom: 16 }}>{error}</div>}

          <div style={{ background: C.card, border: `1px solid ${C.border}`, borderRadius: 10, padding: 16, marginBottom: 16 }}>
            <div style={{ fontWeight: 700, fontSize: 14, color: C.text, marginBottom: 14 }}>Vault</div>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", padding: "10px 0", borderBottom: `1px solid ${C.border}` }}>
              <span style={{ color: C.muted, fontSize: 13 }}>Master Password Unlock</span>
              <span style={{ color: C.text, fontSize: 13 }}>{unlocked ? "Unlocked" : "Locked"}</span>
            </div>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", padding: "10px 0" }}>
              <span style={{ color: C.muted, fontSize: 13 }}>PIN Lock</span>
              <label style={{ display: "flex", alignItems: "center", gap: 8, cursor: "pointer", margin: 0 }}>
                <input type="checkbox" checked={pinLock} onChange={(e) => handleUpdateSettings({ lock_on_windows_lock: e.target.checked })} style={{ accentColor: C.accent }} />
                <span style={{ color: C.text, fontSize: 13 }}>Enable PIN lock</span>
              </label>
            </div>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", padding: "10px 0" }}>
              <span style={{ color: C.muted, fontSize: 13 }}>Autofill</span>
              <label style={{ display: "flex", alignItems: "center", gap: 8, cursor: "pointer", margin: 0 }}>
                <input type="checkbox" checked={autofill} onChange={(e) => handleUpdateSettings({ lock_on_minimize: e.target.checked })} style={{ accentColor: C.accent }} />
                <span style={{ color: C.text, fontSize: 13 }}>Enable autofill</span>
              </label>
            </div>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", padding: "10px 0" }}>
              <span style={{ color: C.muted, fontSize: 13 }}>Auto-lock (minutes)</span>
              <input type="number" value={autoLockMinutes ?? ""} onChange={(e) => handleUpdateSettings({ auto_lock_minutes: e.target.value ? parseInt(e.target.value) : null })} style={{
                background: C.inputBg, border: `1px solid ${C.border}`, borderRadius: 4, color: C.text, padding: "4px 8px", fontSize: 12, width: 60,
              }} />
            </div>
            <button onClick={handleDeleteVault} style={{
              background: "transparent", border: `1px solid #c0392b33`, color: "#c0392b", borderRadius: 6,
              padding: "8px 14px", fontSize: 13, cursor: "pointer", marginTop: 12,
            }}>{ICP("delete")} Delete Vault</button>
          </div>

          <div style={{ background: C.card, border: `1px solid ${C.border}`, borderRadius: 10, padding: 16 }}>
            <div style={{ fontWeight: 700, fontSize: 14, color: C.text, marginBottom: 14 }}>Security</div>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", padding: "10px 0", borderBottom: `1px solid ${C.border}` }}>
              <span style={{ color: C.muted, fontSize: 13 }}>Clipboard Auto-clear</span>
              <span style={{ color: C.text, fontSize: 13 }}>30s</span>
            </div>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", padding: "10px 0" }}>
              <span style={{ color: C.muted, fontSize: 13 }}>Vault Verification</span>
              <span style={{ color: "#27ae60", fontSize: 12, fontWeight: 600 }}>Verified</span>
            </div>
          </div>
        </div>
      )}

      <div style={{
        background: isDark ? "#161616" : "#e8e8e8", borderTop: `1px solid ${C.border}`, display: "flex", justifyContent: "space-around", padding: "8px 0",
      }}>
        <button onClick={() => { setSelectedEntry(null); setView("entries"); }} style={{
          background: "transparent", border: "none", color: view === "entries" ? C.accent : C.muted,
          fontSize: 20, cursor: "pointer", padding: 8,
        }} title="Entries">{ICP("entries")}</button>
        {unlocked && (
          <button onClick={() => { manualNavRef.current = true; setSelectedEntry(null); setView("settings"); }} style={{
            background: "transparent", border: "none", color: view === "settings" ? C.accent : C.muted,
            fontSize: 20, cursor: "pointer", padding: 8,
          }} title="Settings">{ICP("settings")}</button>
        )}
      </div>

    </div>
  );
}

const root = createRoot(document.getElementById("root")!);
root.render(<Popup />);
