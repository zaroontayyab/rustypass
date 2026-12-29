use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

pub const VAULT_FORMAT_VERSION: u32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VaultMeta {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: u32,
    pub recovery_key_salt: Option<Vec<u8>>,
    pub settings: VaultSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultSettings {
    pub auto_lock_minutes: Option<u32>,
    pub lock_on_windows_lock: bool,
    pub lock_on_minimize: bool,
    pub lock_on_close: bool,
    pub clipboard_timeout_seconds: u32,
    pub theme: String,
    pub accent_color: String,
}

impl Default for VaultSettings {
    fn default() -> Self {
        Self {
            auto_lock_minutes: None,
            lock_on_windows_lock: true,
            lock_on_minimize: false,
            lock_on_close: false,
            clipboard_timeout_seconds: 30,
            theme: "dark".to_string(),
            accent_color: "#E87932".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedVault {
    pub version: u32,
    pub salt: Vec<u8>,
    pub encrypted_kek: Vec<u8>,
    pub encrypted_data: Vec<u8>,
    pub checksum: String,
    #[serde(default)]
    pub settings: VaultSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VaultData {
    pub entries: Vec<Entry>,
    pub folders: Vec<Folder>,
    pub tags: Vec<Tag>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[derive(PartialEq, Eq, Copy)]
pub enum EntryType {
    Login,
    SecureNote,
    CreditCard,
    DebitCard,
    Identity,
    Wifi,
    SshKey,
    SoftwareLicense,
    Custom,
}

impl Default for EntryType {
    fn default() -> Self {
        EntryType::Login
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Entry {
    pub id: String,
    pub entry_type: EntryType,
    pub title: String,
    pub username: Option<String>,
    pub password: Option<SecretString>,
    pub url: Option<String>,
    pub email: Option<String>,
    pub notes: Option<String>,
    pub folder_id: Option<String>,
    pub tags: Vec<String>,
    pub favorite: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    // Credit/Debit card fields
    pub cardholder: Option<String>,
    pub card_number: Option<SecretString>,
    pub expiry_date: Option<String>,
    pub cvv: Option<SecretString>,
    // Identity fields
    pub full_name: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub date_of_birth: Option<String>,
    // Wi-Fi fields
    pub network_name: Option<String>,
    pub security_type: Option<String>,
    // SSH fields
    pub host: Option<String>,
    pub port: Option<u16>,
    pub private_key: Option<SecretString>,
    pub public_key: Option<String>,
    pub passphrase: Option<SecretString>,
    // Software License fields
    pub product_name: Option<String>,
    pub license_key: Option<SecretString>,
    pub vendor: Option<String>,
    pub purchase_date: Option<String>,
    pub license_expiry_date: Option<String>,
    // Custom fields
    pub custom_fields: Vec<CustomField>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomField {
    pub id: String,
    pub name: String,
    pub value: SecretString,
    pub field_type: CustomFieldType,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum CustomFieldType {
    #[default]
    Text,
    Password,
    Url,
    Email,
    Number,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SecretString(pub String);

impl Zeroize for SecretString {
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

impl Drop for SecretString {
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl std::fmt::Display for SecretString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "***REDACTED***")
    }
}

impl Entry {
    pub fn new_login(title: &str) -> Self {
        let now = Utc::now();
        Entry {
            id: uuid::Uuid::new_v4().to_string(),
            entry_type: EntryType::Login,
            title: title.to_string(),
            created_at: now,
            updated_at: now,
            ..Default::default()
        }
    }

    pub fn new_secure_note(title: &str) -> Self {
        let now = Utc::now();
        Entry {
            id: uuid::Uuid::new_v4().to_string(),
            entry_type: EntryType::SecureNote,
            title: title.to_string(),
            created_at: now,
            updated_at: now,
            ..Default::default()
        }
    }

    pub fn new_credit_card(title: &str) -> Self {
        let now = Utc::now();
        Entry {
            id: uuid::Uuid::new_v4().to_string(),
            entry_type: EntryType::CreditCard,
            title: title.to_string(),
            created_at: now,
            updated_at: now,
            ..Default::default()
        }
    }

    pub fn new_identity(title: &str) -> Self {
        let now = Utc::now();
        Entry {
            id: uuid::Uuid::new_v4().to_string(),
            entry_type: EntryType::Identity,
            title: title.to_string(),
            created_at: now,
            updated_at: now,
            ..Default::default()
        }
    }

    pub fn new_wifi(title: &str) -> Self {
        let now = Utc::now();
        Entry {
            id: uuid::Uuid::new_v4().to_string(),
            entry_type: EntryType::Wifi,
            title: title.to_string(),
            created_at: now,
            updated_at: now,
            ..Default::default()
        }
    }

    pub fn new_ssh_key(title: &str) -> Self {
        let now = Utc::now();
        Entry {
            id: uuid::Uuid::new_v4().to_string(),
            entry_type: EntryType::SshKey,
            title: title.to_string(),
            created_at: now,
            updated_at: now,
            ..Default::default()
        }
    }

    pub fn new_software_license(title: &str) -> Self {
        let now = Utc::now();
        Entry {
            id: uuid::Uuid::new_v4().to_string(),
            entry_type: EntryType::SoftwareLicense,
            title: title.to_string(),
            created_at: now,
            updated_at: now,
            ..Default::default()
        }
    }

    pub fn new_custom(title: &str) -> Self {
        let now = Utc::now();
        Entry {
            id: uuid::Uuid::new_v4().to_string(),
            entry_type: EntryType::Custom,
            title: title.to_string(),
            created_at: now,
            updated_at: now,
            ..Default::default()
        }
    }

    pub fn is_sensitive_field_visible(&self) -> bool {
        false
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultSummary {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub entry_count: usize,
    pub is_locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityFinding {
    pub id: String,
    pub entry_id: String,
    pub entry_title: String,
    pub severity: SecuritySeverity,
    pub title: String,
    pub description: String,
    pub recommendation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SecuritySeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordStrength {
    pub score: u8,
    pub feedback: Vec<String>,
    pub suggestions: Vec<String>,
    pub entropy_bits: f64,
}

impl VaultMeta {
    pub fn new(name: String) -> Self {
        let now = Utc::now();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            created_at: now,
            updated_at: now,
            version: VAULT_FORMAT_VERSION,
            recovery_key_salt: None,
            settings: VaultSettings::default(),
        }
    }
}

impl VaultData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_entry(&mut self, entry: Entry) {
        self.entries.push(entry);
    }

    pub fn remove_entry(&mut self, id: &str) -> bool {
        let len = self.entries.len();
        self.entries.retain(|e| e.id != id);
        self.entries.len() != len
    }

    pub fn get_entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn get_entry_mut(&mut self, id: &str) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|e| e.id == id)
    }

    pub fn add_folder(&mut self, folder: Folder) {
        self.folders.push(folder);
    }

    pub fn remove_folder(&mut self, id: &str) -> bool {
        let len = self.folders.len();
        self.folders.retain(|f| f.id != id);
        self.folders.len() != len
    }

    pub fn get_folder(&self, id: &str) -> Option<&Folder> {
        self.folders.iter().find(|f| f.id == id)
    }

    pub fn add_tag(&mut self, tag: Tag) {
        if !self.tags.iter().any(|t| t.id == tag.id) {
            self.tags.push(tag);
        }
    }

    pub fn search(&self, query: &str) -> Vec<&Entry> {
        let q = query.to_lowercase();
        self.entries
            .iter()
            .filter(|e| {
                e.title.to_lowercase().contains(&q)
                    || e.username.as_ref().map_or(false, |u| u.to_lowercase().contains(&q))
                    || e.url.as_ref().map_or(false, |u| u.to_lowercase().contains(&q))
                    || e.email.as_ref().map_or(false, |e| e.to_lowercase().contains(&q))
                    || e.notes.as_ref().map_or(false, |n| n.to_lowercase().contains(&q))
                    || e.tags.iter().any(|t| t.to_lowercase().contains(&q))
            })
            .collect()
    }
}



