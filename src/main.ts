import "./styles.css";
import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";

const brandIcon = '/32x32.png';

// SVG Icons
const ICONS: Record<string, string> = {
  vault: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>',
  all: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="14" y="14" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/></svg>',
  favorites: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>',
  folders: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>',
  notes: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="16" y1="13" x2="8" y2="13"/><line x1="16" y1="17" x2="8" y2="17"/></svg>',
  cards: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="1" y="4" width="22" height="16" rx="2"/><line x1="1" y1="10" x2="23" y2="10"/></svg>',
  identities: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/></svg>',
  wifi: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M5 12.55a11 11 0 0 1 14.08 0"/><path d="M1.42 9a16 16 0 0 1 21.16 0"/><path d="M8.53 16.11a6 6 0 0 1 6.95 0"/><circle cx="12" cy="20" r="1"/></svg>',
  ssh: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 2l-2 2m-7.61 7.61a5.5 5.5 0 1 1-7.778 7.778 5.5 5.5 0 0 1 7.777-7.777zm0 0L15.5 7.5m0 0l3 3L22 7l-3-3m-3.5 3.5L19 4"/></svg>',
  licenses: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="16" y1="13" x2="8" y2="13"/><line x1="16" y1="17" x2="8" y2="17"/><polyline points="10 9 9 9 8 9"/></svg>',
  generator: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2v4m0 12v4M4.93 4.93l2.83 2.83m8.48 8.48l2.83 2.83M2 12h4m12 0h4M4.93 19.07l2.83-2.83m8.48-8.48l2.83-2.83"/></svg>',
  security: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>',
  settings: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>',
  search: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>',
  copy: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>',
  edit: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/><path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z"/></svg>',
  delete: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="3 6 5 6 21 6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/></svg>',
  plus: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>',
  lock: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>',
  eye: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg>',
  eye_off: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.45 18.45 0 0 1-2.16 3.19m-6.72-1.07a3 3 0 1 1-4.24-4.24"/><line x1="1" y1="1" x2="23" y2="23"/></svg>',
  globe: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>',

  download: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>',
  x: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>',
  upload: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" y1="3" x2="12" y2="15"/></svg>',
  mail: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 4h16c1.1 0 2 .9 2 2v12c0 1.1-.9 2-2 2H4c-1.1 0-2-.9-2-2V6c0-1.1.9-2 2-2z"/><polyline points="22,6 12,13 2,6"/></svg>',
  card: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="1" y="4" width="22" height="16" rx="2"/><line x1="1" y1="10" x2="23" y2="10"/></svg>',
  user: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/></svg>',
};

function icon(name: string): string {
  return ICONS[name] || '';
}

(window as any).togglePwVisibility = function(inputId: string, btn: HTMLElement) {
    const input = document.getElementById(inputId) as HTMLInputElement;
    if (!input) return;
    const showing = input.type === 'text';
    input.type = showing ? 'password' : 'text';
    btn.innerHTML = showing ? icon('eye') : icon('eye_off');
};

// Types
interface VaultListItem { name: string; }
interface EntryListItem {
    id: string; entry_type: string; title: string; username: string | null; url: string | null;
    email: string | null; folder_id: string | null; tags: string[]; favorite: boolean;
    created_at: string; updated_at: string;
}
interface VaultMeta {
    id: string; name: string; created_at: string; updated_at: string; version: number;
    settings: { theme: string; accent_color: string; auto_lock_minutes: number | null; clipboard_timeout_seconds: number; };
}

interface ImportResult {
    vault_name: string;
    entries_imported: number;
    folders_imported: number;
    tags_imported: number;
}
interface Folder { id: string; name: string; parent_id: string | null; created_at: string; }
interface Tag { id: string; name: string; color: string | null; created_at: string; }
interface PasswordStrength { score: number; feedback: string[]; suggestions: string[]; entropy_bits: number; }
interface GeneratePasswordResponse { password: string; strength: PasswordStrength; }
interface Entry {
    id: string; entry_type: string; title: string; username: string | null; password: string | null;
    url: string | null; email: string | null; notes: string | null; folder_id: string | null;
    tags: string[]; favorite: boolean; created_at: string; updated_at: string;
    cardholder: string | null; card_number: string | null; expiry_date: string | null; cvv: string | null;
    full_name: string | null; phone: string | null; address: string | null; date_of_birth: string | null;
    network_name: string | null; security_type: string | null; host: string | null; port: number | null;
    private_key: string | null; public_key: string | null; passphrase: string | null;
    product_name: string | null; license_key: string | null; vendor: string | null;
    purchase_date: string | null; license_expiry_date: string | null;
    custom_fields: { id: string; name: string; value: string; field_type: string }[];
}

type Page = 'vaults' | 'all' | 'favorites' | 'folders' | 'notes' | 'cards' | 'identities' | 'wifi' | 'ssh' | 'licenses' | 'generator' | 'security' | 'settings';

let currentPage: Page = 'vaults';
let currentVault: VaultMeta | null = null;
let entries: EntryListItem[] = [];
let folders: Folder[] = [];
let tags: Tag[] = [];
let selectedEntry: Entry | null = null;
let isUnlocked = false;

const $ = (sel: string) => document.querySelector(sel) as HTMLElement;
const $$ = (sel: string) => Array.from(document.querySelectorAll(sel)) as HTMLElement[];

function toast(msg: string, type: 'success' | 'error' | 'info' = 'info') {
    const t = document.createElement('div');
    t.className = `toast toast-${type}`;
    t.innerHTML = `<span class="toast-icon">${type === 'success' ? '✓' : type === 'error' ? '✕' : 'ℹ'}</span><span>${msg}</span>`;
    document.body.appendChild(t);
    requestAnimationFrame(() => t.classList.add('show'));
    setTimeout(() => { t.classList.remove('show'); setTimeout(() => t.remove(), 300); }, 3000);
}

function showConfirm(title: string, message: string): Promise<boolean> {
    return new Promise((resolve) => {
        const overlay = document.createElement('div');
        overlay.className = 'modal-overlay';
        overlay.innerHTML = '<div class="modal"><h2>' + title + '</h2><p style="color:var(--text-muted);margin-bottom:20px">' + message + '</p><div class="modal-actions"><button class="btn" id="confirmCancel">Cancel</button><button class="btn btn-danger" id="confirmOk">Confirm</button></div></div>';
        document.body.appendChild(overlay);
        overlay.querySelector('#confirmCancel')!.addEventListener('click', function() { overlay.remove(); resolve(false); });
        overlay.querySelector('#confirmOk')!.addEventListener('click', function() { overlay.remove(); resolve(true); });
    });
}

function showPrompt(title: string, label: string, placeholder?: string): Promise<string | null> {
    return new Promise((resolve) => {
        const overlay = document.createElement('div');
        overlay.className = 'modal-overlay';
        overlay.innerHTML = '<div class="modal"><h2>' + title + '</h2><div class="form-group"><label>' + label + '</label><input type="text" id="promptInput" class="form-input" placeholder="' + (placeholder || '') + '" /></div><div class="modal-actions"><button class="btn" id="promptCancel">Cancel</button><button class="btn btn-primary" id="promptOk">OK</button></div></div>';
        document.body.appendChild(overlay);
        const input = overlay.querySelector('#promptInput') as HTMLInputElement;
        input.focus();
        overlay.querySelector('#promptCancel')!.addEventListener('click', function() { overlay.remove(); resolve(null); });
        overlay.querySelector('#promptOk')!.addEventListener('click', function() { const v = input.value; overlay.remove(); resolve(v || null); });
        input.addEventListener('keydown', function(e: KeyboardEvent) { if (e.key === 'Enter') { const v = input.value; overlay.remove(); resolve(v || null); } });
    });
}

function showPasswordPrompt(title: string): Promise<string | null> {
    return new Promise((resolve) => {
        const overlay = document.createElement('div');
        overlay.className = 'modal-overlay';
        overlay.innerHTML = '<div class="modal"><h2>' + title + '</h2><div class="form-group"><label>Master Password</label><div class="input-with-action"><input type="password" id="promptPw" class="form-input" placeholder="Enter master password" /><button class="icon-btn" title="Show/Hide" onclick="togglePwVisibility(\'promptPw\', this)">' + icon('eye') + '</button></div></div><div class="modal-actions"><button class="btn" id="promptCancel">Cancel</button><button class="btn btn-primary" id="promptOk">Unlock</button></div></div>';
        document.body.appendChild(overlay);
        const input = overlay.querySelector('#promptPw') as HTMLInputElement;
        input.focus();
        overlay.querySelector('#promptCancel')!.addEventListener('click', function() { overlay.remove(); resolve(null); });
        overlay.querySelector('#promptOk')!.addEventListener('click', function() { const v = input.value; overlay.remove(); resolve(v || null); });
        input.addEventListener('keydown', function(e: KeyboardEvent) { if (e.key === 'Enter') { const v = input.value; overlay.remove(); resolve(v || null); } });
    });
}

function renderShell() {
    const app = $('#app');
    app.innerHTML = `
        <div class="app-layout">
            <aside class="sidebar">
                <div class="sidebar-brand">
                    <div class="brand-icon"><img src="${brandIcon}" alt="RustyPass" style="width:24px;height:24px" /></div>
                    <span class="brand-name">RustyPass</span>
                </div>
                <nav class="sidebar-nav">
                    <div class="nav-section">
                        <button class="nav-item active" data-page="vaults">${icon('vault')}<span>Vaults</span></button>
                        <button class="nav-item" data-page="all">${icon('all')}<span>All Items</span></button>
                        <button class="nav-item" data-page="favorites">${icon('favorites')}<span>Favorites</span></button>
                        <button class="nav-item" data-page="folders">${icon('folders')}<span>Folders</span></button>
                    </div>
                    <div class="nav-section">
                        <div class="nav-label">Categories</div>
                        <button class="nav-item" data-page="notes">${icon('notes')}<span>Secure Notes</span></button>
                        <button class="nav-item" data-page="cards">${icon('cards')}<span>Credit Cards</span></button>
                        <button class="nav-item" data-page="identities">${icon('identities')}<span>Identities</span></button>
                        <button class="nav-item" data-page="wifi">${icon('wifi')}<span>Wi-Fi</span></button>
                        <button class="nav-item" data-page="ssh">${icon('ssh')}<span>SSH Keys</span></button>
                        <button class="nav-item" data-page="licenses">${icon('licenses')}<span>Licenses</span></button>
                    </div>
                    <div class="nav-section">
                        <button class="nav-item" data-page="generator">${icon('generator')}<span>Generator</span></button>
                        ${isUnlocked ? '<button class="nav-item" data-page="security">' + icon('security') + '<span>Security</span></button>' : ''}
                        <button class="nav-item" data-page="settings">${icon('settings')}<span>Settings</span></button>
                    </div>
                </nav>
                <div class="sidebar-footer">
                </div>
            </aside>
            <main class="main-content">
                <header class="main-header">
                    <h1 id="pageTitle">Vaults</h1>
                    <div class="header-actions">
                        <div class="search-box">
                            ${icon('search')}
                            <input type="text" id="searchInput" placeholder="Search entries..." />
                        </div>
                        <button id="newEntryBtn" class="btn btn-primary">${icon('plus')}<span>New Entry</span></button>
                    </div>
                </header>
                <div id="contentArea" class="content-area"></div>
            </main>
            <aside class="detail-panel" id="detailPanel">
                <div class="detail-empty">
                    <div class="detail-empty-icon">${icon('all')}</div>
                    <p>Select an entry to view details</p>
                </div>
            </aside>
        </div>
    `;

    $$('.nav-item').forEach(btn => {
        btn.addEventListener('click', () => {
            $$('.nav-item').forEach(b => b.classList.remove('active'));
            btn.classList.add('active');
            currentPage = btn.getAttribute('data-page') as Page;
            const label = btn.querySelector('span')?.textContent || '';
            $('#pageTitle').textContent = label;
            renderContent();
        });
    });

    $('#lockBtn')?.addEventListener('click', async () => {
        await invoke('lock_vault');
        isUnlocked = false;
        currentVault = null;
        currentPage = 'vaults';
        renderContent();
        toast('Vault locked', 'info');
    });

    $('#searchInput').addEventListener('input', async (e) => {
        const q = (e.target as HTMLInputElement).value;
        if (q.length > 1) {
            const results = await invoke<EntryListItem[]>('search_entries', { req: { query: q } });
            entries = results;
            renderEntryList();
        } else if (q.length === 0) {
            await loadEntries();
            renderEntryList();
        }
    });

    $('#newEntryBtn').addEventListener('click', () => showNewEntryDialog());
    setupActivityTracking();
}

async function loadEntries() {
    if (!isUnlocked) return;
    entries = await invoke<EntryListItem[]>('list_entries');
    folders = await invoke<Folder[]>('list_folders');
    tags = await invoke<Tag[]>('list_tags');
}

function renderContent() {
    const area = $('#contentArea');
    if (!isUnlocked && currentPage !== 'vaults' && currentPage !== 'settings') {
        area.innerHTML = `<div class="empty-state"><div class="empty-icon">${icon('lock')}</div><h2>Vault Locked</h2><p>Please unlock a vault to continue.</p></div>`;
        return;
    }
    switch (currentPage) {
        case 'vaults': renderVaults(area); break;
        case 'all': renderEntryList(area); break;
        case 'favorites': renderFavorites(area); break;
        case 'folders': renderFolders(area); break;
        case 'generator': renderGenerator(area); break;
        case 'security': renderSecurity(area); break;
        case 'settings': renderSettings(area); break;
        default: renderEntryList(area, currentPage); break;
    }
}

async function renderVaults(area: HTMLElement) {
    const vaults = await invoke<VaultListItem[]>('list_vaults');
    const unlocked = await invoke<boolean>('is_vault_unlocked');
    isUnlocked = unlocked;
    area.innerHTML = `
        <div class="vault-grid">
            <div class="vault-card create-vault-card" id="createVaultCard">
                <div class="vault-icon">${icon('plus')}</div>
                <div class="vault-name">Create New Vault</div>
            </div>
            ${vaults.map(v => `
                <div class="vault-card" data-vault="${v.name}">
                    <div class="vault-icon">${icon('vault')}</div>
                    <div class="vault-name">${v.name}</div>
                    <div class="vault-actions">
                        ${currentVault?.name === v.name
                            ? '<button class="btn btn-sm" data-lock="' + v.name + '">Unlocked</button>'
                            : '<button class="btn btn-sm" data-unlock="' + v.name + '">Locked</button>'}
                        <button class="btn btn-sm btn-danger" data-delete="${v.name}">Delete</button>
                    </div>
                </div>
            `).join('')}
        </div>
    `;
    $('#createVaultCard').addEventListener('click', showCreateVaultDialog);
    $$('[data-unlock]').forEach(btn => {
        btn.addEventListener('click', async () => {
            const name = btn.getAttribute('data-unlock')!;
            const pw = await showPasswordPrompt('Unlock Vault');
            if (!pw) return;
            try {
                await invoke('unlock_vault_cmd', { req: { name, password: pw } });
                isUnlocked = true;
                currentVault = await invoke<VaultMeta | null>('get_vault_info');
                await applySettings();
                toast('Vault unlocked', 'success');
                currentPage = 'all';
                $$('.nav-item').forEach(b => b.classList.remove('active'));
                $('[data-page="all"]')?.classList.add('active');
                $('#pageTitle').textContent = 'All Items';
                await loadEntries();
                renderContent();
            } catch (e) { toast(String(e), 'error'); }
        });
    });
    $$('[data-lock]').forEach(btn => {
        btn.addEventListener('click', async () => {
            try {
                await invoke('lock_vault');
                isUnlocked = false;
                currentVault = null;
                toast('Vault locked', 'success');
                renderVaults($('#contentArea') as HTMLElement);
            } catch (e) { toast(String(e), 'error'); }
        });
    });
    $$('[data-delete]').forEach(btn => {
        btn.addEventListener('click', async () => {
            const name = btn.getAttribute('data-delete')!;
            if (!(await showConfirm('Delete Vault', `Delete vault "${name}"? This cannot be undone.`))) return;
            try {
                await invoke('delete_vault_cmd', { name });
                toast('Vault deleted', 'success');
                renderContent();
            } catch (e) { toast(String(e), 'error'); }
        });
    });
}

function showCreateVaultDialog() {
    const overlay = document.createElement('div');
    overlay.className = 'modal-overlay';
    overlay.innerHTML = `
        <div class="modal">
            <h2>Create Vault</h2>
            <div class="form-group"><label>Vault Name</label><input type="text" id="vaultName" class="form-input" placeholder="My Vault" /></div>
            <div class="form-group"><label>Master Password</label><div class="input-with-action"><input type="password" id="vaultPw" class="form-input" placeholder="Strong master password" /><button class="icon-btn" title="Show/Hide" onclick="togglePwVisibility('vaultPw', this)">${icon('eye')}</button></div></div>
            <div class="form-group"><label>Confirm Password</label><div class="input-with-action"><input type="password" id="vaultPwConfirm" class="form-input" placeholder="Confirm password" /><button class="icon-btn" title="Show/Hide" onclick="togglePwVisibility('vaultPwConfirm', this)">${icon('eye')}</button></div></div>
            <div class="modal-actions">
                <button class="btn" id="cancelVault">Cancel</button>
                <button class="btn btn-primary" id="createVault">Create</button>
            </div>
        </div>
    `;
    document.body.appendChild(overlay);
    $('#cancelVault').addEventListener('click', () => overlay.remove());
    $('#createVault').addEventListener('click', async () => {
        const name = (document.getElementById('vaultName') as HTMLInputElement).value;
        const pw = (document.getElementById('vaultPw') as HTMLInputElement).value;
        const pw2 = (document.getElementById('vaultPwConfirm') as HTMLInputElement).value;
        if (!name || !pw) { toast('Name and password required', 'error'); return; }
        if (pw !== pw2) { toast('Passwords do not match', 'error'); return; }
        try {
            await invoke('create_vault_cmd', { req: { name, password: pw } });
            toast('Vault created', 'success');
            overlay.remove();
            isUnlocked = true;
            currentVault = await invoke<VaultMeta | null>('get_vault_info');
            await applySettings();
            currentPage = 'all';
            $$('.nav-item').forEach(b => b.classList.remove('active'));
            $('[data-page="all"]')?.classList.add('active');
            $('#pageTitle').textContent = 'All Items';
            await loadEntries();
            renderContent();
        } catch (e) { toast(String(e), 'error'); }
    });
}

function renderEntryList(area?: HTMLElement, filterType?: string) {
    const container = area || $('#contentArea');
    let filtered = entries;
    if (filterType && filterType !== 'all') {
        const typeMap: Record<string, string> = { 'notes': 'SecureNote', 'cards': 'CreditCard', 'identities': 'Identity', 'wifi': 'Wifi', 'ssh': 'SshKey', 'licenses': 'SoftwareLicense' };
        const t = typeMap[filterType];
        if (t) filtered = entries.filter(e => e.entry_type === t);
    }
    if (filtered.length === 0) {
        container.innerHTML = `<div class="empty-state"><div class="empty-icon">${icon('all')}</div><h2>No entries</h2><p>Create your first entry to get started.</p></div>`;
        return;
    }
    container.innerHTML = `
        <div class="entry-list">
            ${filtered.map(e => `
                <div class="entry-card ${selectedEntry?.id === e.id ? 'selected' : ''}" data-id="${e.id}">
                    <div class="entry-icon">${getEntryIcon(e.entry_type)}</div>
                    <div class="entry-info">
                        <div class="entry-title">${e.title}</div>
                        <div class="entry-subtitle">${e.username || e.email || e.url || ''}</div>
                    </div>
                    <div class="entry-meta">
                        ${e.favorite ? '<span class="fav-star">★</span>' : ''}
                        <span class="entry-type-badge">${e.entry_type}</span>
                    </div>
                </div>
            `).join('')}
        </div>
    `;
    $$('.entry-card').forEach(card => {
        card.addEventListener('click', async () => {
            const id = card.getAttribute('data-id')!;
            const entry = await invoke<Entry | null>('get_entry', { id });
            if (entry) {
                selectedEntry = entry;
                renderDetailPanel(entry);
                $$('.entry-card').forEach(c => c.classList.remove('selected'));
                card.classList.add('selected');
            }
        });
    });
}

function getEntryIcon(type: string): string {
    const icons: Record<string, string> = {
        'Login': icon('globe'), 'SecureNote': icon('notes'), 'CreditCard': icon('card'),
        'DebitCard': icon('card'), 'Identity': icon('user'), 'Wifi': icon('wifi'),
        'SshKey': icon('ssh'), 'SoftwareLicense': icon('licenses'), 'Custom': icon('settings'),
    };
    return icons[type] || icon('all');
}

function renderDetailPanel(entry: Entry) {
    const panel = $('#detailPanel');
    panel.innerHTML = `
        <div class="detail-header">
            <h2>${entry.title}</h2>
            <div class="detail-actions">
                <button class="btn btn-sm btn-icon" id="editEntry" title="Edit">${icon('edit')}</button>
                <button class="btn btn-sm btn-icon btn-danger" id="deleteEntry" title="Delete">${icon('delete')}</button>
            </div>
        </div>
        <div class="detail-body">
            ${entry.username ? `<div class="detail-field"><label>Username</label><div class="field-value">${entry.username}<button class="icon-btn" data-copy="${entry.username}" title="Copy">${icon('copy')}</button></div></div>` : ''}
            ${entry.password ? `<div class="detail-field"><label>Password</label><div class="field-value"><span class="secret" data-secret="${entry.password}">••••••••</span><button class="icon-btn reveal-btn" title="Reveal">${icon('eye')}</button><button class="icon-btn" data-copy="${entry.password}" title="Copy">${icon('copy')}</button></div></div>` : ''}
            ${entry.url ? `<div class="detail-field"><label>URL</label><div class="field-value"><a href="${entry.url}" target="_blank">${entry.url}</a></div></div>` : ''}
            ${entry.email ? `<div class="detail-field"><label>Email</label><div class="field-value">${entry.email}</div></div>` : ''}
            ${entry.notes ? `<div class="detail-field"><label>Notes</label><div class="field-value">${entry.notes}</div></div>` : ''}
            ${entry.cardholder ? `<div class="detail-field"><label>Cardholder</label><div class="field-value">${entry.cardholder}</div></div>` : ''}
            ${entry.card_number ? `<div class="detail-field"><label>Card Number</label><div class="field-value"><span class="secret">••••••••</span></div></div>` : ''}
            ${entry.full_name ? `<div class="detail-field"><label>Full Name</label><div class="field-value">${entry.full_name}</div></div>` : ''}
            ${entry.network_name ? `<div class="detail-field"><label>Network</label><div class="field-value">${entry.network_name}</div></div>` : ''}
            ${entry.host ? `<div class="detail-field"><label>Host</label><div class="field-value">${entry.host}:${entry.port || 22}</div></div>` : ''}
            ${entry.product_name ? `<div class="detail-field"><label>Product</label><div class="field-value">${entry.product_name}</div></div>` : ''}
            ${entry.license_key ? `<div class="detail-field"><label>License Key</label><div class="field-value"><span class="secret">••••••••</span></div></div>` : ''}
            <div class="detail-meta">
                <div><span>Created</span> ${new Date(entry.created_at).toLocaleString()}</div>
                <div><span>Updated</span> ${new Date(entry.updated_at).toLocaleString()}</div>
            </div>
        </div>
    `;
    $$('.icon-btn[data-copy]').forEach(btn => {
        btn.addEventListener('click', async () => {
            const text = btn.getAttribute('data-copy')!;
            await navigator.clipboard.writeText(text);
            clipboardLastCopied = text;
            toast('Copied to clipboard', 'success');
        });
    });
    $$('.reveal-btn').forEach(btn => {
        btn.addEventListener('click', () => {
            const span = btn.parentElement?.querySelector('.secret') as HTMLElement;
            if (span) {
                const secret = span.getAttribute('data-secret');
                if (secret) {
                    span.textContent = span.textContent === '••••••••' ? secret : '••••••••';
                }
            }
        });
    });
    $('#deleteEntry').addEventListener('click', async () => {
        if (!(await showConfirm('Delete Entry', 'Delete this entry?'))) return;
        await invoke('delete_entry', { req: { id: entry.id } });
        selectedEntry = null;
        $('#detailPanel').innerHTML = '<div class="detail-empty"><div class="detail-empty-icon">' + icon('all') + '</div><p>Select an entry to view details</p></div>';
        await loadEntries();
        renderEntryList();
        toast('Entry deleted', 'success');
    });
    $('#editEntry').addEventListener('click', () => showEditEntryDialog(entry));
}

function renderFavorites(area: HTMLElement) {
    const favs = entries.filter(e => e.favorite);
    if (favs.length === 0) {
        area.innerHTML = `<div class="empty-state"><div class="empty-icon">${icon('favorites')}</div><h2>No favorites</h2><p>Star entries to see them here.</p></div>`;
        return;
    }
    area.innerHTML = `<div class="entry-list">${favs.map(e => `<div class="entry-card" data-id="${e.id}"><div class="entry-icon">${getEntryIcon(e.entry_type)}</div><div class="entry-info"><div class="entry-title">${e.title}</div><div class="entry-subtitle">${e.username || ''}</div></div></div>`).join('')}</div>`;
}

function renderFolders(area: HTMLElement) {
    area.innerHTML = `
        <div class="page-header"><button class="btn btn-primary" id="newFolderBtn">${icon('plus')}<span>New Folder</span></button></div>
        <div class="folder-grid">${folders.map(f => `<div class="folder-card">${icon('folders')}<span>${f.name}</span></div>`).join('')}</div>
    `;
    $('#newFolderBtn')?.addEventListener('click', async () => {
        const name = await showPrompt('New Folder', 'Folder name', 'My Folder');
        if (!name) return;
        await invoke('create_folder', { req: { name, parent_id: null } });
        await loadEntries();
        renderFolders(area);
        toast('Folder created', 'success');
    });
}

function renderGenerator(area: HTMLElement) {
    area.innerHTML = `
        <div class="generator-view">
            <div class="gen-header">
                <h2>Password Generator</h2>
                <p class="gen-desc">Generate strong, secure passwords using a cryptographically secure random number generator.</p>
            </div>
            <div class="gen-result-card">
                <input type="text" id="genPassword" readonly class="gen-output" />
                <div class="gen-result-actions">
                    <button class="btn btn-icon" id="copyGen" title="Copy">${icon('copy')}</button>
                    <button class="btn btn-primary" id="regenBtn">${icon('generator')}<span>Generate</span></button>
                </div>
            </div>
            <div class="gen-options-card">
                <div class="option-row">
                    <label>Length <span id="lenVal" class="len-badge">16</span></label>
                    <input type="range" id="genLength" min="8" max="64" value="16" class="slider" />
                </div>
                <div class="option-grid">
                    <label class="toggle-label"><input type="checkbox" id="genUpper" checked /><span class="toggle-switch"></span>Uppercase (A-Z)</label>
                    <label class="toggle-label"><input type="checkbox" id="genLower" checked /><span class="toggle-switch"></span>Lowercase (a-z)</label>
                    <label class="toggle-label"><input type="checkbox" id="genNumbers" checked /><span class="toggle-switch"></span>Numbers (0-9)</label>
                    <label class="toggle-label"><input type="checkbox" id="genSymbols" checked /><span class="toggle-switch"></span>Symbols (!@#...)</label>
                </div>
                <div class="option-grid">
                    <label class="toggle-label"><input type="checkbox" id="genExcludeAmbig" /><span class="toggle-switch"></span>Exclude Ambiguous</label>
                    <label class="toggle-label"><input type="checkbox" id="genExcludeSimilar" /><span class="toggle-switch"></span>Exclude Similar</label>
                </div>
            </div>
            <div id="strengthInfo" class="strength-card"></div>
        </div>
    `;
    const gen = async () => {
        const req = {
            length: parseInt((document.getElementById('genLength') as HTMLInputElement).value),
            uppercase: (document.getElementById('genUpper') as HTMLInputElement).checked,
            lowercase: (document.getElementById('genLower') as HTMLInputElement).checked,
            numbers: (document.getElementById('genNumbers') as HTMLInputElement).checked,
            symbols: (document.getElementById('genSymbols') as HTMLInputElement).checked,
            exclude_ambiguous: (document.getElementById('genExcludeAmbig') as HTMLInputElement).checked,
            exclude_similar: (document.getElementById('genExcludeSimilar') as HTMLInputElement).checked,
            custom_chars: null, passphrase: false, word_count: null, separator: null,
        };
        const res = await invoke<GeneratePasswordResponse>('generate_password', { req });
        (document.getElementById('genPassword') as HTMLInputElement).value = res.password;
        const scorePercent = (res.strength.score / 5) * 100;
        const scoreColor = res.strength.score >= 4 ? '#27ae60' : res.strength.score >= 3 ? '#f39c12' : '#c0392b';
        $('#strengthInfo').innerHTML = `
            <div class="strength-header">
                <span>Strength</span>
                <span class="strength-score" style="color:${scoreColor}">${res.strength.score}/5</span>
            </div>
            <div class="strength-bar-track"><div class="strength-bar-fill" style="width:${scorePercent}%;background:${scoreColor}"></div></div>
            <div class="strength-details">
                <div class="strength-entropy">Entropy: ${res.strength.entropy_bits.toFixed(1)} bits</div>
                ${res.strength.feedback.map(f => `<div class="strength-feedback">${f}</div>`).join('')}
                ${res.strength.suggestions.map(s => `<div class="strength-suggestion">• ${s}</div>`).join('')}
            </div>
        `;
    };
    $('#regenBtn').addEventListener('click', gen);
    $('#copyGen').addEventListener('click', async () => {
        const pw = (document.getElementById('genPassword') as HTMLInputElement).value;
        await navigator.clipboard.writeText(pw);
        clipboardLastCopied = pw;
        toast('Password copied to clipboard', 'success');
    });
    $('#genLength').addEventListener('input', (e) => {
        $('#lenVal').textContent = (e.target as HTMLInputElement).value;
    });
    gen();
}

function renderSecurity(area: HTMLElement) {
    area.innerHTML = `
        <div class="security-view">
            <h2>Security Center</h2>
            <p class="security-desc">Analyzing your vault for security issues. All analysis is performed locally.</p>
            <div class="security-grid">
                <div class="security-card">
                    <div class="security-card-icon">${icon('security')}</div>
                    <div class="security-card-title">Weak Passwords</div>
                    <div class="security-card-value" id="weakCount">0</div>
                </div>
                <div class="security-card">
                    <div class="security-card-icon">${icon('security')}</div>
                    <div class="security-card-title">Reused Passwords</div>
                    <div class="security-card-value" id="reusedCount">0</div>
                </div>
                <div class="security-card">
                    <div class="security-card-icon">${icon('security')}</div>
                    <div class="security-card-title">Incomplete Entries</div>
                    <div class="security-card-value" id="incompleteCount">0</div>
                </div>
            </div>
            <div class="security-note">
                <strong>Privacy Note:</strong> RustyPass does not send passwords to any online service. 
                Compromised password checking requires a locally installed dataset.
            </div>
        </div>
    `;
}

async function renderSettings(area: HTMLElement) {
    let settings: any = null;
    try { settings = await invoke<any>('get_settings'); } catch { settings = null; }
    const theme = settings?.theme || 'dark';
    const accent = settings?.accent_color || '#E87932';
    const autoLock = settings?.auto_lock_minutes ?? null;
    const clipTimeout = settings?.clipboard_timeout_seconds ?? 15;

    area.innerHTML = `
        <div class="settings-view">
            <h2>Settings</h2>
            <div class="settings-card">
                <h3>Appearance</h3>
                <div class="setting-row">
                    <label>Theme</label>
                    <select id="themeSelect" class="setting-select">
                        <option value="dark" ${theme === 'dark' ? 'selected' : ''}>Dark</option>
                        <option value="light" ${theme === 'light' ? 'selected' : ''}>Light</option>
                    </select>
                </div>
                <div class="setting-row">
                    <label>Accent Color</label>
                    <select id="accentColor" class="setting-select">
                        <option value="#E87932" ${accent === '#E87932' ? 'selected' : ''}>Orange (Default)</option>
                        <option value="#3498db" ${accent === '#3498db' ? 'selected' : ''}>Blue</option>
                        <option value="#27ae60" ${accent === '#27ae60' ? 'selected' : ''}>Green</option>
                        <option value="#9b59b6" ${accent === '#9b59b6' ? 'selected' : ''}>Purple</option>
                        <option value="#e74c3c" ${accent === '#e74c3c' ? 'selected' : ''}>Red</option>
                        <option value="#1abc9c" ${accent === '#1abc9c' ? 'selected' : ''}>Teal</option>
                        <option value="#f39c12" ${accent === '#f39c12' ? 'selected' : ''}>Amber</option>
                        <option value="#808080" ${accent === '#808080' ? 'selected' : ''}>Grey</option>
                    </select>
                </div>
            </div>
            <div class="settings-card" style="${isUnlocked ? '' : 'display:none'}">
                <h3>Security</h3>
                <div class="setting-row">
                    <label>Auto-lock Timeout</label>
                    <select id="autoLockSelect" class="setting-select">
                        <option value="" ${autoLock === null ? 'selected' : ''}>Never</option>
                        <option value="1" ${autoLock === 1 ? 'selected' : ''}>1 minute</option>
                        <option value="5" ${autoLock === 5 ? 'selected' : ''}>5 minutes</option>
                        <option value="10" ${autoLock === 10 ? 'selected' : ''}>10 minutes</option>
                        <option value="15" ${autoLock === 15 ? 'selected' : ''}>15 minutes</option>
                        <option value="30" ${autoLock === 30 ? 'selected' : ''}>30 minutes</option>
                    </select>
                </div>
                <div class="setting-row">
                    <label>Clipboard Timeout</label>
                    <select id="clipTimeout" class="setting-select">
                        <option value="15" ${clipTimeout === 15 ? 'selected' : ''}>15 seconds</option>
                        <option value="30" ${clipTimeout === 30 ? 'selected' : ''}>30 seconds</option>
                        <option value="60" ${clipTimeout === 60 ? 'selected' : ''}>60 seconds</option>
                        <option value="120" ${clipTimeout === 120 ? 'selected' : ''}>120 seconds</option>
                    </select>
                </div>
            </div>
            <div class="settings-card">
                <h3>Import Vault</h3>
                <div style="display:flex;gap:8px;margin-bottom:12px">
                    <button class="btn btn-sm btn-primary" id="catExportBtn" type="button">Export</button>
                    <button class="btn btn-sm" id="catImportBtn" type="button">Import</button>
                </div>
                <div id="exportPanel">
                    <div class="setting-row">
                        <label>Vault</label>
                        <select id="exportVaultSelect" class="setting-select">
<option value="" selected style="color:var(--text-muted)">Select a Vault</option>
                        </select>
                    </div>
                    <div class="setting-row" style="${isUnlocked ? '' : 'display:none'}">
                        <label>Export Format</label>
<select id="exportFormat" class="setting-select">
                        <option value="" selected style="color:var(--text-muted)">Select a Format</option>
                        <option value="json">JSON</option>
                            <option value="csv">CSV</option>
                            <option value="encrypted">Encrypted JSON</option>
                            <option value="zip">ZIP</option>
                            <option value="encrypted-zip">Encrypted ZIP</option>
                        </select>
                    </div>
                    <div class="setting-row" id="exportPasswordRow" style="${isUnlocked ? '' : 'display:none'}">
                        <label>Export Password</label>
                        <input type="password" id="exportPassword" class="form-input" placeholder="Required for encrypted exports" />
                    </div>
                    <div style="display:flex;gap:8px">
                        ${isUnlocked ? '<button id="exportVaultBtn" class="btn btn-sm">' + (icon('download') || '') + ' Export</button>' : ''}
                    </div>
                </div>
                <div id="importPanel" style="display:none">
                    <div id="importDropZone" style="border:2px dashed var(--border);border-radius:8px;padding:24px;text-align:center;color:var(--text-muted);cursor:pointer;margin-top:8px">
                        <div style="font-size:24px;margin-bottom:8px">${icon('upload')}</div>
                        <div style="font-weight:600">Import</div>
                        <div style="font-size:11px;margin-top:6px">Max 50 MB. Supported: .json, .csv, .zip, encrypted json, encrypted zip</div>
                    </div>
                </div>
                <input type="file" id="importFile" accept=".rustypass,.csv,.json,.zip" style="display:none" />
            </div>
            <div class="settings-card">
                <h3>About</h3>
             <div class="about-info">
                      <div><strong>RustyPass</strong> v0.1.0</div>
                      <div>License: Apache 2.0</div>
                      <div>Offline-first password manager</div>
                  </div>
             </div>
            <div class="settings-actions" style="margin-top:16px;display:flex;justify-content:flex-end">
                <button id="applySettingsBtn" class="btn btn-primary">Apply</button>
            </div>
        </div>
    `;

    document.documentElement.setAttribute('data-theme', theme);
    document.documentElement.style.setProperty('--accent', accent);
    document.documentElement.style.setProperty('--accent-hover', accent);

    const updateExportVisibility = () => {
        const fmt = (document.getElementById('exportFormat') as HTMLSelectElement).value;
        const encrypted = fmt === 'encrypted' || fmt === 'encrypted-zip';
        const plaintext = fmt === 'json' || fmt === 'csv';
        const pwRow = document.getElementById('exportPasswordRow') as HTMLElement;
        const warn = document.getElementById('exportWarning') as HTMLElement;
        if (pwRow) pwRow.style.display = encrypted ? '' : 'none';
        if (warn) warn.style.display = plaintext ? '' : 'none';
    };
    document.getElementById('exportFormat')?.addEventListener('change', updateExportVisibility);
    updateExportVisibility();

    const vaultSelect = document.getElementById('exportVaultSelect') as HTMLSelectElement | null;
    if (vaultSelect) {
        try {
            const vaults = await invoke<VaultListItem[]>('list_vaults');
            vaultSelect.innerHTML = '<option value="" selected style="color:var(--text-muted)">Select a Vault</option>' + vaults.map(v => `<option value="${v.name}">${v.name}</option>`).join('');
        } catch { /* ignore */ }
    }

    const catExportBtn = document.getElementById('catExportBtn');
    const catImportBtn = document.getElementById('catImportBtn');
    const exportPanel = document.getElementById('exportPanel');
    const importPanel = document.getElementById('importPanel');
    const setCategory = (cat: 'export' | 'import') => {
        if (exportPanel) exportPanel.style.display = cat === 'export' ? '' : 'none';
        if (importPanel) importPanel.style.display = cat === 'import' ? '' : 'none';
        catExportBtn?.classList.toggle('btn-primary', cat === 'export');
        catImportBtn?.classList.toggle('btn-primary', cat === 'import');
    };
    catExportBtn?.addEventListener('click', () => setCategory('export'));
    catImportBtn?.addEventListener('click', () => setCategory('import'));
    setCategory('export');

    const updateSelectColor = () => {
        const vs = document.getElementById('exportVaultSelect') as HTMLSelectElement | null;
        const fs = document.getElementById('exportFormat') as HTMLSelectElement | null;
        if (vs) vs.style.color = vs.value ? '' : 'var(--text-muted)';
        if (fs) fs.style.color = fs.value ? '' : 'var(--text-muted)';
        const btn = document.getElementById('exportVaultBtn') as HTMLButtonElement | null;
        if (btn) {
            const ok = !!vs?.value && !!fs?.value;
            btn.disabled = !ok;
            btn.style.cursor = ok ? '' : 'not-allowed';
            btn.style.opacity = ok ? '' : '0.5';
        }
    };
    document.getElementById('exportVaultSelect')?.addEventListener('change', updateSelectColor);
    document.getElementById('exportFormat')?.addEventListener('change', updateSelectColor);
    updateSelectColor();

    $('#exportVaultBtn')?.addEventListener('click', async () => {
        const selectedVault = (document.getElementById('exportVaultSelect') as HTMLSelectElement)?.value || currentVault?.name || '';
        const format = (document.getElementById('exportFormat') as HTMLSelectElement).value;
        if (!selectedVault) { toast('Please select a vault', 'error'); return; }
        if (!format) { toast('Please select a format', 'error'); return; }
        if (selectedVault && (!currentVault || currentVault.name !== selectedVault)) {
            const pw = await promptPassword('Unlock Vault', `Enter master password for '${selectedVault}':`);
            if (pw == null) return;
            try {
                await invoke('unlock_vault_cmd', { req: { name: selectedVault, password: pw } });
                isUnlocked = true;
                currentVault = await invoke<VaultMeta | null>('get_vault_info');
                await applySettings();
                renderContent();
            } catch (e) { toast(String(e), 'error'); return; }
        }
        const password = (document.getElementById('exportPassword') as HTMLInputElement).value;
        try {
            let content: string | Uint8Array;
            let defaultName: string;
            let filters: any[];

            if (format === 'json') {
                content = await invoke<string>('export_vault_json');
                defaultName = 'rustypass-export.json';
                filters = [{ name: 'JSON', extensions: ['json'] }];
            } else if (format === 'csv') {
                content = await invoke<string>('export_vault_csv');
                defaultName = 'rustypass-export.csv';
                filters = [{ name: 'CSV', extensions: ['csv'] }];
            } else if (format === 'encrypted') {
                if (!password) { toast('Export password is required for encrypted exports', 'error'); return; }
                content = await invoke<string>('export_vault_encrypted', { password });
                defaultName = 'rustypass-export-encrypted.json';
                filters = [{ name: 'Encrypted JSON', extensions: ['json'] }];
            } else if (format === 'zip') {
                const buf = await invoke('export_vault_zip');
                content = buf as unknown as Uint8Array;
                defaultName = 'rustypass-export.zip';
                filters = [{ name: 'ZIP Archive', extensions: ['zip'] }];
            } else if (format === 'encrypted-zip') {
                if (!password) { toast('Export password is required for encrypted exports', 'error'); return; }
                const buf = await invoke('export_vault_encrypted_zip', { password });
                content = buf as unknown as Uint8Array;
                defaultName = 'rustypass-export-encrypted.zip';
                filters = [{ name: 'Encrypted ZIP', extensions: ['zip'] }];
            } else {
                toast('Unknown export format', 'error');
                return;
            }

            const selected = await save({
                defaultPath: defaultName,
                filters,
            });

            if (!selected) {
                toast('Export cancelled', 'info');
                return;
            }

            const bytes = typeof content === 'string'
                ? new TextEncoder().encode(content)
                : content;

            await invoke('save_export_file', { path: selected, content: Array.from(bytes) });
            toast('Export saved', 'success');
        } catch (e) { toast(String(e), 'error'); }
    });
    $('#importVaultBtn')?.addEventListener('click', () => {
        $('#importFile')?.click();
    });
    const dropZone = document.getElementById('importDropZone');
    const importInput = document.getElementById('importFile') as HTMLInputElement;
    if (dropZone && importInput) {
        dropZone.addEventListener('dragover', (e) => { e.preventDefault(); dropZone.style.borderColor = 'var(--accent)'; });
        dropZone.addEventListener('dragleave', () => { dropZone.style.borderColor = 'var(--border)'; });
        dropZone.addEventListener('drop', (e) => {
            e.preventDefault();
            dropZone.style.borderColor = 'var(--border)';
            const file = e.dataTransfer?.files?.[0];
            if (!file) return;
            const dt = new DataTransfer();
            dt.items.add(file);
            importInput.files = dt.files;
            importInput.dispatchEvent(new Event('change'));
        });
        dropZone.addEventListener('click', () => importInput.click());
    }

    $('#importFile')?.addEventListener('change', async (e) => {
        const input = e.target as HTMLInputElement;
        const file = input.files?.[0];
        if (!file) return;
        try {
            const buf = await file.arrayBuffer();
            const bytes = new Uint8Array(buf);
            let b64 = '';
            const chunk = 0x2000;
            for (let i = 0; i < bytes.length; i += chunk) {
                b64 += String.fromCharCode(...bytes.slice(i, i + chunk));
            }
            const fileBase64 = btoa(b64);

            let filePassword: string | null = null;
            let preview: any;
            try {
                preview = await invoke('preview_import', { req: { file_base64: fileBase64, password: null } });
            } catch (err) {
                const msg = String(err);
                if (msg === 'NEEDS_PASSWORD') {
                    filePassword = await promptPassword('Encrypted file', 'This export is encrypted. Enter the file password:');
                    if (filePassword == null) { input.value = ''; return; }
                    try {
                        preview = await invoke('preview_import', { req: { file_base64: fileBase64, password: filePassword } });
                    } catch (err2) {
                        toast(String(err2 === 'NEEDS_PASSWORD' ? 'Wrong file password' : err2), 'error');
                        input.value = '';
                        return;
                    }
                } else {
                    toast(msg, 'error');
                    input.value = '';
                    return;
                }
            }

            await showImportModal(fileBase64, filePassword, preview);
        } catch (err) { toast(String(err), 'error'); }
        input.value = '';
    });
    // Change detection
    const originalTheme = theme;
    const originalAccent = accent;
    const originalAutoLock = autoLock === null ? '' : String(autoLock);
    const originalClip = String(clipTimeout);

    const applyBtn = document.getElementById('applySettingsBtn') as HTMLButtonElement;
    applyBtn.disabled = true;

    const checkChanges = () => {
        const curTheme = (document.getElementById('themeSelect') as HTMLSelectElement).value;
        const curAccent = (document.getElementById('accentColor') as HTMLSelectElement).value;
        const curAutoLock = (document.getElementById('autoLockSelect') as HTMLSelectElement).value;
        const curClip = (document.getElementById('clipTimeout') as HTMLSelectElement).value;
        const changed = curTheme !== originalTheme || curAccent !== originalAccent || curAutoLock !== originalAutoLock || curClip !== originalClip;
        applyBtn.disabled = !changed;
    };

    ['themeSelect', 'accentColor', 'autoLockSelect', 'clipTimeout'].forEach(id => {
        document.getElementById(id)?.addEventListener('change', checkChanges);
        document.getElementById(id)?.addEventListener('input', checkChanges);
    });

    $('#applySettingsBtn')?.addEventListener('click', async () => {
        const theme = (document.getElementById('themeSelect') as HTMLSelectElement).value;
        const accent = (document.getElementById('accentColor') as HTMLSelectElement).value;
        const autoLock = (document.getElementById('autoLockSelect') as HTMLSelectElement).value;
        const clip = (document.getElementById('clipTimeout') as HTMLSelectElement).value;
        try {
            await invoke('update_settings', { req: { theme, accent_color: accent, auto_lock_minutes: autoLock ? parseInt(autoLock) : null, clipboard_timeout_seconds: parseInt(clip) } });
            document.documentElement.setAttribute('data-theme', theme);
            document.documentElement.style.setProperty('--accent', accent);
            document.documentElement.style.setProperty('--accent-hover', accent);
            startAutoLockTimer(parseInt(autoLock) || null);
            startClipboardTimer(parseInt(clip) || 15);
            toast('Settings applied', 'success');
            applyBtn.disabled = true;
        } catch (e) { toast(String(e), 'error'); }
    });
}

function showNewEntryDialog() {
    const overlay = document.createElement('div');
    overlay.className = 'modal-overlay';
    overlay.innerHTML = `
        <div class="modal modal-large">
            <div class="modal-header">
                <h2>New Entry</h2>
                <button class="modal-close" id="closeEntry">${icon('plus')}</button>
            </div>
            <div class="form-group">
                <label>Type</label>
                <select id="entryType" class="form-select">
                    <option value="login">Login</option>
                    <option value="secure_note">Secure Note</option>
                    <option value="credit_card">Credit Card</option>
                    <option value="identity">Identity</option>
                    <option value="wifi">Wi-Fi</option>
                    <option value="ssh_key">SSH Key</option>
                    <option value="software_license">Software License</option>
                    <option value="custom">Custom</option>
                </select>
            </div>
            <div class="form-group">
                <label>Title</label>
                <input type="text" id="entryTitle" placeholder="Entry title" class="form-input" />
            </div>
            <div id="entryFields"></div>
            <div class="modal-actions">
                <button class="btn" id="cancelEntry">Cancel</button>
                <button class="btn btn-primary" id="saveEntry">Save Entry</button>
            </div>
        </div>
    `;
    document.body.appendChild(overlay);
    const renderFields = () => {
        const type = (document.getElementById('entryType') as HTMLSelectElement).value;
        const fields = document.getElementById('entryFields')!;
        if (type === 'login') {
            fields.innerHTML = `
                <div class="form-row">
                    <div class="form-group"><label>Username</label><input type="text" id="fUsername" class="form-input" /></div>
                    <div class="form-group"><label>Password</label><div class="input-with-action"><input type="password" id="fPassword" class="form-input" /><button class="icon-btn" id="togglePwBtn" title="Show/Hide" onclick="togglePwVisibility('fPassword', this)">${icon('eye')}</button><button class="icon-btn" id="genPwBtn" title="Generate">${icon('generator')}</button></div></div>
                </div>
                <div class="form-group"><label>URL</label><input type="text" id="fUrl" class="form-input" placeholder="https://" /></div>
                <div class="form-group"><label>Email</label><input type="text" id="fEmail" class="form-input" /></div>
                <div class="form-group"><label>Notes</label><textarea id="fNotes" class="form-textarea"></textarea></div>
            `;
        } else if (type === 'secure_note') {
            fields.innerHTML = `<div class="form-group"><label>Content</label><textarea id="fNotes" class="form-textarea" style="min-height:150px"></textarea></div>`;
        } else if (type === 'credit_card') {
            fields.innerHTML = `
                <div class="form-group"><label>Cardholder</label><input type="text" id="fCardholder" class="form-input" /></div>
                <div class="form-group"><label>Card Number</label><input type="text" id="fCardNumber" class="form-input" /></div>
                <div class="form-row">
                    <div class="form-group"><label>Expiry</label><input type="text" id="fExpiry" class="form-input" placeholder="MM/YY" /></div>
                    <div class="form-group"><label>CVV</label><input type="text" id="fCvv" class="form-input" /></div>
                </div>
                <div class="form-group"><label>Notes</label><textarea id="fNotes" class="form-textarea"></textarea></div>
            `;
        } else {
            fields.innerHTML = `<div class="form-group"><label>Notes</label><textarea id="fNotes" class="form-textarea"></textarea></div>`;
        }
    };
    renderFields();
    (document.getElementById('entryType') as HTMLSelectElement).addEventListener('change', renderFields);
    const attachGen = () => {
        const btn = document.getElementById('genPwBtn');
        if (btn) {
            btn.addEventListener('click', async () => {
                try {
                    const res = await invoke<GeneratePasswordResponse>('generate_password', { req: { length: 16, uppercase: true, lowercase: true, numbers: true, symbols: true, exclude_ambiguous: false, exclude_similar: false, custom_chars: null, passphrase: false, word_count: null, separator: null } });
                    const input = document.getElementById('fPassword') as HTMLInputElement;
                    if (input) input.value = res.password;
                } catch (e) { toast(String(e), 'error'); }
            });
        }
    };
    attachGen();
    (document.getElementById('entryType') as HTMLSelectElement).addEventListener('change', () => { renderFields(); attachGen(); });
    $('#closeEntry').addEventListener('click', () => overlay.remove());
    $('#cancelEntry').addEventListener('click', () => overlay.remove());
    $('#saveEntry').addEventListener('click', async () => {
        const type = (document.getElementById('entryType') as HTMLSelectElement).value;
        const title = (document.getElementById('entryTitle') as HTMLInputElement).value;
        if (!title) { toast('Title required', 'error'); return; }
        const val = (id: string) => (document.getElementById(id) as HTMLInputElement)?.value || null;
        try {
            await invoke('create_entry', {
                req: {
                    entry_type: type, title,
                    username: val('fUsername'), password: val('fPassword'),
                    url: val('fUrl'), email: val('fEmail'), notes: val('fNotes'),
                    folder_id: null, tags: [], favorite: false,
                    cardholder: val('fCardholder'), card_number: val('fCardNumber'),
                    expiry_date: val('fExpiry'), cvv: val('fCvv'),
                    full_name: null, phone: null, address: null, date_of_birth: null,
                    network_name: null, security_type: null, host: null, port: null,
                    private_key: null, public_key: null, passphrase: null,
                    product_name: null, license_key: null, vendor: null,
                    purchase_date: null, license_expiry_date: null, custom_fields: null,
                }
            });
            toast('Entry created', 'success');
            overlay.remove();
            await loadEntries();
            renderEntryList();
        } catch (e) { toast(String(e), 'error'); }
    });
}

async function showEditEntryDialog(entry: Entry) {
    const overlay = document.createElement('div');
    overlay.className = 'modal-overlay';
    overlay.innerHTML = `
        <div class="modal modal-large">
            <div class="modal-header"><h2>Edit Entry</h2><button class="modal-close" id="closeEntry">${icon('plus')}</button></div>
            <div class="form-group"><label>Title</label><input type="text" id="entryTitle" class="form-input" value="${entry.title}" /></div>
            <div class="form-group"><label>Username</label><input type="text" id="fUsername" class="form-input" value="${entry.username || ''}" /></div>
            <div class="form-group"><label>Password</label><div class="input-with-action single-btn"><input type="password" id="fPassword" class="form-input" value="${entry.password || ''}" /><button class="icon-btn" id="toggleEditPwBtn" title="Show/Hide" onclick="togglePwVisibility('fPassword', this)">${icon('eye')}</button></div></div>
            <div class="form-group"><label>URL</label><input type="text" id="fUrl" class="form-input" value="${entry.url || ''}" /></div>
            <div class="form-group"><label>Email</label><input type="text" id="fEmail" class="form-input" value="${entry.email || ''}" /></div>
            <div class="form-group"><label>Notes</label><textarea id="fNotes" class="form-textarea">${entry.notes || ''}</textarea></div>
            <div class="modal-actions"><button class="btn" id="cancelEntry">Cancel</button><button class="btn btn-primary" id="saveEntry">Save</button></div>
        </div>
    `;
    document.body.appendChild(overlay);
    const val = (id: string) => (document.getElementById(id) as HTMLInputElement)?.value || null;
    $('#closeEntry').addEventListener('click', () => overlay.remove());
    $('#cancelEntry').addEventListener('click', () => overlay.remove());
    $('#saveEntry').addEventListener('click', async () => {
        try {
            await invoke('update_entry', { req: { id: entry.id, title: val('entryTitle') || entry.title, username: val('fUsername'), password: val('fPassword'), url: val('fUrl'), email: val('fEmail'), notes: val('fNotes') } });
            toast('Entry updated', 'success');
            overlay.remove();
            await loadEntries();
            const updated = await invoke<Entry | null>('get_entry', { id: entry.id });
            if (updated) { selectedEntry = updated; renderDetailPanel(updated); }
            renderEntryList();
        } catch (e) { toast(String(e), 'error'); }
    });
}

async function applySettings() {
    const settings = await invoke<any>('get_settings');
    if (settings) {
        document.documentElement.setAttribute('data-theme', settings.theme || 'dark');
        document.documentElement.style.setProperty('--accent', settings.accent_color || '#E87932');
        document.documentElement.style.setProperty('--accent-hover', settings.accent_color || '#E87932');
        startAutoLockTimer(settings.auto_lock_minutes ?? null);
        startClipboardTimer(settings.clipboard_timeout_seconds ?? 15);
    }
}

let autoLockTimerId: number | null = null;
let clipboardTimerId: number | null = null;
let clipboardLastCopied: string | null = null;

function startAutoLockTimer(minutes: number | null) {
    if (autoLockTimerId !== null) {
        clearInterval(autoLockTimerId);
        autoLockTimerId = null;
    }
    if (!minutes || minutes <= 0) return;
    const seconds = minutes * 60;
    autoLockTimerId = window.setInterval(async () => {
        try {
            const unlocked = await invoke<boolean>('is_vault_unlocked');
            if (unlocked) {
                await invoke('lock_vault');
                isUnlocked = false;
                currentVault = null;
                currentPage = 'vaults';
                renderShell();
                const vaults = await invoke<VaultListItem[]>('list_vaults');
                showUnlockModal(vaults[0]?.name ?? '');
                toast('Vault auto-locked due to inactivity', 'info');
            }
        } catch { /* ignore */ }
    }, seconds * 1000);
}

function startClipboardTimer(seconds: number) {
    if (clipboardTimerId !== null) {
        clearInterval(clipboardTimerId);
        clipboardTimerId = null;
    }
    if (!seconds || seconds <= 0) return;
    clipboardTimerId = window.setInterval(() => {
        if (clipboardLastCopied) {
            try {
                navigator.clipboard.readText().then(text => {
                    if (text === clipboardLastCopied) {
                        navigator.clipboard.writeText('');
                        clipboardLastCopied = null;
                        toast('Clipboard cleared for security', 'info');
                    }
                });
            } catch { /* ignore */ }
        }
    }, seconds * 1000);
}

function recordActivity() {
    // Activity is used by the backend AutoLockManager; frontend tracks via timers
}

async function init() {
    const unlocked = await invoke<boolean>('is_vault_unlocked');
    isUnlocked = unlocked;
    if (unlocked) {
        currentVault = await invoke<VaultMeta | null>('get_vault_info');
        await loadEntries();
        await applySettings();
    }
    renderShell();
    if (unlocked) {
        renderContent();
    } else {
        const vaults = await invoke<VaultListItem[]>('list_vaults');
        showUnlockModal(vaults[0]?.name ?? '');
    }
}

function downloadBlob(blob: Blob, filename: string) {
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
}

function setupActivityTracking() {
    const events = ['mousedown', 'mousemove', 'keypress', 'scroll', 'touchstart', 'click'];
    events.forEach(evt => {
        document.addEventListener(evt, recordActivity, { passive: true });
    });
}

async function showUnlockModal(defaultName: string) {
    const overlay = document.createElement('div');
    overlay.className = 'modal-overlay';
    overlay.innerHTML = `
        <div class="modal">
            <h2>Unlock Vault</h2>
            <div class="form-group"><label>Vault Name</label><input type="text" id="umName" class="form-input" value="${defaultName}" placeholder="My Vault" /></div>
            <div class="form-group"><label>Master Password</label><div class="input-with-action"><input type="password" id="umPw" class="form-input" placeholder="Enter master password" /><button class="icon-btn" id="toggleUnlockPw" title="Show/Hide" onclick="togglePwVisibility('umPw', this)">${icon('eye')}</button></div></div>
            <div class="modal-actions">
                <button class="btn" id="umCancel">Cancel</button>
                <button class="btn btn-primary" id="umUnlock">Unlock</button>
            </div>
        </div>
    `;
    document.body.appendChild(overlay);
    const name = () => (document.getElementById('umName') as HTMLInputElement).value;
    const pw = () => (document.getElementById('umPw') as HTMLInputElement).value;
    const doUnlock = async () => {
        try {
            await invoke('unlock_vault_cmd', { req: { name: name(), password: pw() } });
            isUnlocked = true;
            currentVault = await invoke<VaultMeta | null>('get_vault_info');
            await applySettings();
            overlay.remove();
            currentPage = 'all';
            $$('.nav-item').forEach(b => b.classList.remove('active'));
            $('[data-page="all"]')?.classList.add('active');
            $('#pageTitle').textContent = 'All Items';
            await loadEntries();
            renderContent();
        } catch (e) { toast(String(e), 'error'); }
    };
    $('#umCancel')?.addEventListener('click', () => overlay.remove());
    $('#umUnlock')?.addEventListener('click', doUnlock);
}

async function promptPassword(title: string, message: string): Promise<string | null> {
    return new Promise((resolve) => {
        const overlay = document.createElement('div');
        overlay.className = 'modal-overlay';
        overlay.innerHTML = `
            <div class="modal" style="max-width:420px">
                <h2>${title}</h2>
                <div class="form-group"><label>${message}</label><input type="password" id="pwInput" class="form-input" placeholder="Password" /></div>
                <div class="modal-actions">
                    <button class="btn" id="pwCancel">Cancel</button>
                    <button class="btn btn-primary" id="pwOk">OK</button>
                </div>
            </div>
        `;
        document.body.appendChild(overlay);
        const input = document.getElementById('pwInput') as HTMLInputElement;
        input.focus();
        const ok = () => { overlay.remove(); resolve(input.value); };
        const cancel = () => { overlay.remove(); resolve(null); };
        $('#pwCancel')?.addEventListener('click', cancel);
        $('#pwOk')?.addEventListener('click', ok);
        overlay.addEventListener('click', (ev: MouseEvent) => { if (ev.target === overlay) cancel(); });
    });
}

async function showImportModal(fileBase64: string, filePassword: string | null, preview: any) {
    const vaults = await invoke<VaultListItem[]>('list_vaults');
    const hasVaults = vaults.length > 0;
    let mode: 'existing' | 'new' = hasVaults ? 'existing' : 'new';
    let selectedVault = vaults[0]?.name ?? '';
    let newVaultName = '';

    const overlay = document.createElement('div');
    overlay.className = 'modal-overlay';
    overlay.innerHTML = `
        <div class="modal" style="max-width:540px">
            <h2>Import Vault</h2>
            <div class="form-group">
                <label>Source file</label>
                <div style="font-size:12px;color:var(--text-muted);line-height:1.5">
                    ${preview.source_vault_name ? `Vault: <b>${preview.source_vault_name}</b><br>` : ''}
                    ${preview.entry_count} entries, ${preview.folder_count} folders, ${preview.tag_count} tags
                </div>
            </div>
            <div class="form-group">
                <label>Import into</label>
                <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center">
                    ${hasVaults ? '<button class="btn ' + (mode === 'existing' ? 'btn-primary' : '') + '" id="importModeExisting" type="button">Existing vault</button><button class="btn ' + (mode === 'new' ? 'btn-primary' : '') + '" id="importModeNew" type="button">Create new vault</button>' : '<span style="font-size:12px;color:var(--text-muted)">No existing vaults available. Create a new vault to import into.</span>'}
                </div>
            </div>
            <div id="importExistingPanel" style="${(!hasVaults || mode !== 'existing') ? 'display:none' : ''}">
                <div class="form-group">
                    <label>Select vault</label>
                    <select id="importVaultSelect" class="form-input">
                        ${vaults.map(v => `<option value="${v.name}">${v.name}</option>`).join('')}
                    </select>
                </div>
                <div class="form-group">
                    <label>Vault master password (unlocks the target vault)</label>
                    <input type="password" id="importExistingPw" class="form-input" placeholder="Master password" />
                </div>
            </div>
            <div id="importNewPanel" style="${(!hasVaults || mode === 'new') ? '' : 'display:none'}">
                <div class="form-group">
                    <label>New vault name</label>
                    <input type="text" id="importNewName" class="form-input" placeholder="My Vault" />
                </div>
                <div class="form-group">
                    <label>New vault master password</label>
                    <input type="password" id="importNewPw" class="form-input" placeholder="Create master password" />
                </div>
            </div>
            <div class="modal-actions">
                <button class="btn" id="importCancel">Cancel</button>
                <button class="btn btn-primary" id="importDo">Import</button>
            </div>
        </div>
    `;
    document.body.appendChild(overlay);

    const setMode = (m: 'existing' | 'new') => {
        mode = m;
        const ex = document.getElementById('importModeExisting') as HTMLButtonElement | null;
        const nw = document.getElementById('importModeNew') as HTMLButtonElement | null;
        if (ex) ex.classList.toggle('btn-primary', m === 'existing');
        if (nw) nw.classList.toggle('btn-primary', m === 'new');
        const exPanel = document.getElementById('importExistingPanel');
        const newPanel = document.getElementById('importNewPanel');
        if (exPanel) exPanel.style.display = m === 'existing' ? '' : 'none';
        if (newPanel) newPanel.style.display = m === 'new' ? '' : 'none';
    };
    $('#importModeExisting')?.addEventListener('click', () => setMode('existing'));
    $('#importModeNew')?.addEventListener('click', () => setMode('new'));
    $('#importVaultSelect')?.addEventListener('change', (ev: Event) => { selectedVault = (ev.target as HTMLSelectElement).value; });

    const doImport = async () => {
        let targetVault: string;
        let newVaultPassword: string | undefined;
        if (mode === 'new') {
            targetVault = (document.getElementById('importNewName') as HTMLInputElement).value.trim();
            newVaultPassword = (document.getElementById('importNewPw') as HTMLInputElement).value || undefined;
            if (!targetVault) { toast('Vault name is required', 'error'); return; }
            if (!newVaultPassword) { toast('Master password is required', 'error'); return; }
        } else {
            targetVault = selectedVault;
            newVaultPassword = (document.getElementById('importExistingPw') as HTMLInputElement).value || undefined;
            if (!newVaultPassword) { toast('Master password is required', 'error'); return; }
        }
        try {
            const res = await invoke<ImportResult>('import_into_vault', {
                req: {
                    file_base64: fileBase64,
                    password: filePassword,
                    target_vault: targetVault,
                    new_vault_password: newVaultPassword,
                }
            });
            overlay.remove();
            toast(`Imported into '${res.vault_name}': ${res.entries_imported} entries, ${res.folders_imported} folders, ${res.tags_imported} tags`, 'success');
            isUnlocked = true;
            currentVault = await invoke<VaultMeta | null>('get_vault_info');
            await applySettings();
            currentPage = 'all';
            $$('.nav-item').forEach(b => b.classList.remove('active'));
            $('[data-page="all"]')?.classList.add('active');
            $('#pageTitle').textContent = 'All Items';
            await loadEntries();
            renderContent();
        } catch (e) {
            toast(String(e === 'NEEDS_PASSWORD' ? 'Wrong file password' : e), 'error');
        }
    };
    $('#importCancel')?.addEventListener('click', () => overlay.remove());
    $('#importDo')?.addEventListener('click', doImport);
    overlay.addEventListener('click', (ev: MouseEvent) => { if (ev.target === overlay) overlay.remove(); });
}

init();
