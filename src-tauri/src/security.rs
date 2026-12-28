use crate::transfer::{self, write_file};
use base64::{engine::general_purpose::STANDARD, Engine};
use ring::{
    aead::{self, Aad, LessSafeKey, Nonce, UnboundKey},
    pbkdf2,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    num::NonZeroU32,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager};
use zeroize::Zeroizing;

mod storage;
pub use storage::Store;
use storage::{convert, header, Wrapped};
const EXPORT: &[u8] = b"mas-rudex/export/1";
const LOCAL: &[u8] = b"mas-rudex/local/1";
const LOCK: &[u8] = b"mas-rudex/lock/1";
const BAD: &str = "Kata sandi salah atau file rusak.";
const IO: &str = "Pengaturan kunci tidak bisa dibaca atau disimpan.";
const LOCKED: &str = "Aplikasi terkunci. Masukkan kata sandi.";
const IDLE: Duration = Duration::from_secs(300);
pub type Key = Zeroizing<[u8; 32]>;

fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| IO)?;
    Ok(bytes)
}

fn derive(password: &str, salt: &[u8]) -> Key {
    let mut key = Zeroizing::new([0; 32]);
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(600_000).unwrap(),
        salt,
        password.as_bytes(),
        key.as_mut(),
    );
    key
}
fn cipher(key: &Key) -> Result<LessSafeKey, String> {
    UnboundKey::new(&aead::AES_256_GCM, key.as_ref())
        .map(LessSafeKey::new)
        .map_err(|_| BAD.into())
}
fn seal_with_prefix(
    key: &Key,
    kind: &[u8],
    prefix: &[u8],
    plain: &[u8],
) -> Result<Vec<u8>, String> {
    let nonce = random::<12>()?;
    let mut data = Vec::with_capacity(prefix.len() + plain.len() + 28);
    data.extend_from_slice(prefix);
    data.extend_from_slice(&nonce);
    let start = data.len();
    data.extend_from_slice(plain);
    let tag = cipher(key)?
        .seal_in_place_separate_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(kind),
            &mut data[start..],
        )
        .map_err(|_| IO)?;
    data.extend_from_slice(tag.as_ref());
    Ok(data)
}
fn open_in_place<'a>(key: &Key, kind: &[u8], data: &'a mut [u8]) -> Result<&'a mut [u8], String> {
    let (nonce, body) = data.split_at_mut_checked(12).ok_or(BAD)?;
    let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| BAD)?;
    cipher(key)?
        .open_in_place(nonce, Aad::from(kind), body)
        .map_err(|_| BAD.into())
}
fn open(key: &Key, kind: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
    let mut bytes = data.to_vec();
    let size = open_in_place(key, kind, &mut bytes)?.len();
    bytes.copy_within(12..12 + size, 0);
    bytes.truncate(size);
    Ok(bytes)
}
fn wrap(password: &str, kind: &[u8], plain: &[u8]) -> Result<Vec<u8>, String> {
    if password.trim().chars().count() < 12 || password.len() > 1024 {
        return Err("Gunakan minimal 12 karakter dan maksimal 1.024 byte.".into());
    }
    let salt = random::<16>()?;
    seal_with_prefix(&derive(password, &salt), kind, &salt, plain)
}
fn unwrap_password(password: &str, kind: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
    if password.len() > 1024 {
        return Err(BAD.into());
    }
    let (salt, body) = data.split_at_checked(16).ok_or(BAD)?;
    open(&derive(password, salt), kind, body)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    encrypted_v1: String,
}

pub fn export(password: &str, text: &str) -> Result<Vec<u8>, String> {
    let bytes = wrap(password, EXPORT, text.as_bytes())?;
    serde_json::to_vec(&Envelope {
        encrypted_v1: STANDARD.encode(bytes),
    })
    .map_err(|_| IO.into())
}
pub fn import(password: &str, text: &str) -> Result<String, String> {
    if text.len() > 45 * 1024 * 1024 {
        return Err(BAD.into());
    }
    let envelope: Envelope = serde_json::from_str(text).map_err(|_| BAD)?;
    let bytes = STANDARD.decode(envelope.encrypted_v1).map_err(|_| BAD)?;
    if bytes.len() > transfer::LIMIT as usize + 44 {
        return Err(BAD.into());
    }
    String::from_utf8(unwrap_password(password, EXPORT, &bytes)?).map_err(|_| BAD.into())
}

pub fn save_local(path: &Path, key: Option<&Key>, text: &str) -> Result<(), String> {
    match key {
        None => write_file(path, text.as_bytes()),
        Some(k) => write_file(path, &seal_with_prefix(k, LOCAL, LOCAL, text.as_bytes())?),
    }
}
pub fn read_local(path: &Path, key: Option<&Key>) -> Result<String, String> {
    use std::io::Read;
    let mut data = Vec::new();
    fs::File::open(path)
        .map_err(|_| "Cadangan lokal tidak ditemukan.")?
        .take(transfer::LIMIT + LOCAL.len() as u64 + 29)
        .read_to_end(&mut data)
        .map_err(|_| IO)?;
    if let Some(body) = data.strip_prefix(LOCAL) {
        data = open(key.ok_or(LOCKED)?, LOCAL, body)?;
    }
    if data.len() as u64 > transfer::LIMIT {
        return Err("Cadangan melebihi 32 MiB.".into());
    }
    String::from_utf8(data).map_err(|_| BAD.into())
}

fn migrate(dir: &Path, key: &Key, enable: bool) -> Result<(), String> {
    use std::io::Read;
    for name in transfer::COPIES {
        let path = dir.join(name);
        if !path.try_exists().map_err(|_| IO)? {
            continue;
        }
        let mut prefix = [0; LOCAL.len()];
        let encrypted = fs::File::open(&path)
            .and_then(|mut f| f.read_exact(&mut prefix))
            .map_err(|_| IO)
            .map(|_| prefix == LOCAL)?;
        if encrypted != enable {
            let text = read_local(&path, Some(key))?;
            save_local(&path, enable.then_some(key), &text)?;
        }
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    Status,
    Touch,
    Lock,
    Unlock {
        password: String,
    },
    Enable {
        password: String,
    },
    Disable {
        password: String,
    },
    Change {
        password: String,
        new_password: String,
    },
}

#[derive(Serialize)]
pub struct Status {
    enabled: bool,
    locked: bool,
    warning: Option<String>,
}

pub struct Gate {
    wrapped: Option<Wrapped>,
    dir: PathBuf,
    enabled: bool,
    key: Option<Key>,
    active: Instant,
    retry: Instant,
}
impl Gate {
    pub fn new(dir: PathBuf) -> Result<Self, String> {
        let wrapped = header(&dir)?;
        let enabled = wrapped.is_some();
        Ok(Self {
            wrapped,
            dir,
            enabled,
            key: None,
            active: Instant::now(),
            retry: Instant::now(),
        })
    }
    fn check_header(&self) -> Result<(), String> {
        if self.wrapped != header(&self.dir)? {
            return Err("Kunci berubah di proses lain. Buka ulang aplikasi.".into());
        }
        Ok(())
    }
    pub fn allowed(&mut self) -> bool {
        if self.active.elapsed() >= IDLE {
            self.key = None
        }
        !self.enabled || self.key.is_some()
    }
    pub fn key(&mut self) -> Result<Option<&Key>, String> {
        if !self.allowed() {
            return Err(LOCKED.into());
        }
        Ok(self.key.as_ref())
    }
    fn verify(&mut self, password: &str) -> Result<Key, String> {
        if Instant::now() < self.retry {
            return Err("Tunggu sebentar sebelum mencoba lagi.".into());
        }
        let key = unwrap_password(password, LOCK, self.wrapped.as_ref().ok_or(LOCKED)?)
            .inspect_err(|_| self.retry = Instant::now() + Duration::from_secs(2))?;
        Ok(Zeroizing::new(key.try_into().map_err(|_| BAD)?))
    }
    fn run(&mut self, action: Action) -> Result<Status, String> {
        if !matches!(action, Action::Lock) {
            self.check_header()?;
        }
        let allowed = self.allowed();
        let mut warning = None;
        let migrate_copies = matches!(&action, Action::Enable { .. } | Action::Unlock { .. });
        match action {
            Action::Status => {}
            Action::Touch if allowed => self.active = Instant::now(),
            Action::Lock => self.key = None,
            Action::Unlock { password } if self.enabled => {
                self.key = Some(self.verify(&password)?);
                self.active = Instant::now();
            }
            Action::Enable { password } if !self.enabled => {
                let key = Zeroizing::new(random::<32>()?);
                let wrapped = wrap(&password, LOCK, key.as_ref())?
                    .try_into()
                    .map_err(|_| IO)?;
                convert(&self.dir, &key, None, Some(&wrapped))?;
                self.wrapped = Some(wrapped);
                self.key = Some(key);
                self.enabled = true;
                self.active = Instant::now();
            }
            Action::Disable { password } if self.enabled && allowed => {
                let key = self.verify(&password)?;
                if let Err(err) = migrate(&self.dir, &key, false)
                    .and_then(|_| convert(&self.dir, &key, self.wrapped.as_ref(), None))
                {
                    migrate(&self.dir, &key, true)?;
                    return Err(err);
                }
                self.wrapped = None;
                self.key = None;
                self.enabled = false;
            }
            Action::Change {
                password,
                new_password,
            } if self.enabled && allowed => {
                let key = self.verify(&password)?;
                let wrapped = wrap(&new_password, LOCK, key.as_ref())?
                    .try_into()
                    .map_err(|_| IO)?;
                convert(&self.dir, &key, self.wrapped.as_ref(), Some(&wrapped))?;
                self.wrapped = Some(wrapped);
            }
            _ => return Err(LOCKED.into()),
        }
        if let Some(key) = &self.key {
            if migrate_copies && migrate(&self.dir, key, true).is_err() {
                warning=Some("Sebagian cadangan lokal belum terenkripsi. Periksa izin folder dan ruang penyimpanan, lalu buka kunci lagi.".into())
            }
        }
        Ok(Status {
            enabled: self.enabled,
            locked: !self.allowed(),
            warning,
        })
    }
}

#[tauri::command]
pub async fn app_lock(app: AppHandle, request: Action) -> Result<Status, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Arc<Store>>();
        let unlock = matches!(&request, Action::Unlock { .. });
        let status = {
            let _file = if matches!(
                &request,
                Action::Enable { .. }
                    | Action::Disable { .. }
                    | Action::Change { .. }
                    | Action::Unlock { .. }
            ) {
                Some(state.exclusive()?)
            } else {
                None
            };
            state.gate.lock().map_err(|_| IO)?.run(request)?
        };
        if unlock {
            app.state::<crate::notifications::Worker>().refresh(true);
        }
        if status.locked {
            app.state::<crate::lan::Service>().cancel()?;
        }
        Ok(status)
    })
    .await
    .map_err(|_| IO.to_owned())?
}

#[cfg(test)]
mod tests {
    use super::*;
    const PASS: &str = "cadangan uji 2027";

    #[test]
    fn password_exports_are_authenticated() {
        let text = r#"{"semester":"Contoh"}"#;
        assert!(export("pendek", text).is_err());
        let file = String::from_utf8(export(PASS, text).unwrap()).unwrap();
        assert!(!file.contains("Contoh"));
        assert_ne!(file.as_bytes(), export(PASS, text).unwrap());
        assert_eq!(import(PASS, &file).unwrap(), text);
        assert!(import("kata sandi lain", &file).is_err());
        let mut e: Envelope = serde_json::from_str(&file).unwrap();
        let mut bytes = STANDARD.decode(&e.encrypted_v1).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        e.encrypted_v1 = STANDARD.encode(bytes);
        assert!(import(PASS, &serde_json::to_string(&e).unwrap()).is_err());
        assert!(import(PASS, r#"{"encrypted_v1":"AA=="}"#).is_err());
    }

    #[test]
    fn lock_survives_restart_and_preserves_backups() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        let path = dir.join(transfer::COPIES[0]);
        let data = r#"{"semester":"Data simulasi"}"#;
        save_local(&path, None, data).unwrap();
        let mut gate = Gate::new(dir.clone()).unwrap();
        assert!(gate.allowed());
        let status = gate
            .run(Action::Enable {
                password: PASS.into(),
            })
            .unwrap();
        assert!(status.enabled && !status.locked && status.warning.is_none());
        assert!(read_local(&path, None).is_err());
        assert_eq!(read_local(&path, gate.key().unwrap()).unwrap(), data);
        let mut gate = Gate::new(dir.clone()).unwrap();
        assert!(gate.key().is_err());
        assert!(gate
            .run(Action::Unlock {
                password: "salah".into()
            })
            .is_err());
        assert!(gate.run(Action::Touch).is_err());
        assert!(gate
            .run(Action::Disable {
                password: PASS.into()
            })
            .is_err());
        gate.retry = Instant::now();
        gate.run(Action::Unlock {
            password: PASS.into(),
        })
        .unwrap();
        gate.active -= IDLE;
        assert!(gate.key().is_err());
        gate.run(Action::Unlock {
            password: PASS.into(),
        })
        .unwrap();
        let new = "kata sandi baru";
        gate.run(Action::Change {
            password: PASS.into(),
            new_password: new.into(),
        })
        .unwrap();
        gate.run(Action::Lock).unwrap();
        assert!(!gate.allowed());
        assert!(gate
            .run(Action::Unlock {
                password: PASS.into()
            })
            .is_err());
        gate.retry = Instant::now();
        gate.run(Action::Unlock {
            password: new.into(),
        })
        .unwrap();
        assert_eq!(read_local(&path, gate.key().unwrap()).unwrap(), data);
        gate.run(Action::Disable {
            password: new.into(),
        })
        .unwrap();
        assert_eq!(read_local(&path, None).unwrap(), data);
        assert!(Gate::new(dir.clone()).unwrap().allowed());
        fs::remove_file(path).unwrap();
        fs::remove_file(dir.join("mas-rudex.sqlite3")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
