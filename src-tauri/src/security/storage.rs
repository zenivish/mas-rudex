use super::{open_in_place, seal_with_prefix, write_file, Gate, Key, IO, LOCKED};
use crate::db::{self, db_error};
use rusqlite::Connection;
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    sync::Mutex,
};
use zeroize::Zeroizing;

const NAME: &str = "mas-rudex.sqlite3";
const MAGIC: &[u8] = b"mas-rudex/sqlite/1";
const INVALID: &str = "Database tidak bisa dibuka. Periksa file dan cadanganmu.";
// ponytail: satu gambar SQLite di memori. Untuk database besar, gunakan penyimpanan terenkripsi per halaman.
const LIMIT: usize = 128 * 1024 * 1024;
const LARGE: &str = "Database terlalu besar untuk mode terkunci (maksimal 128 MiB).";
pub(super) type Wrapped = [u8; 76];

pub(super) fn header(dir: &Path) -> Result<Option<Wrapped>, String> {
    let path = dir.join(NAME);
    if !path.try_exists().map_err(|_| IO)? {
        return Ok(None);
    }
    let mut f = File::open(path).map_err(|_| IO)?;
    if f.metadata().map_err(|_| IO)?.len() == 0 {
        return Ok(None);
    }
    let mut id = [0; MAGIC.len()];
    f.read_exact(&mut id).map_err(|_| INVALID)?;
    if &id[..16] == b"SQLite format 3\0" {
        return Ok(None);
    }
    if id != MAGIC {
        return Err(INVALID.into());
    }
    let mut wrapped = [0; 76];
    f.read_exact(&mut wrapped).map_err(|_| INVALID)?;
    Ok(Some(wrapped))
}

fn encrypted(dir: &Path, key: &Key, wrapped: &Wrapped) -> Result<Connection, String> {
    let prefix = [MAGIC, wrapped].concat();
    let mut bytes = Zeroizing::new(Vec::new());
    File::open(dir.join(NAME))
        .map_err(|_| IO)?
        .take((LIMIT + prefix.len() + 29) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| IO)?;
    if !bytes.starts_with(&prefix) {
        return Err(INVALID.into());
    }
    let body = &mut bytes[prefix.len()..];
    if body.len() > LIMIT + 28 {
        return Err(LARGE.into());
    }
    let data = open_in_place(key, &prefix, body).map_err(|_| INVALID)?;
    let mut conn = Connection::open_in_memory().map_err(db_error)?;
    conn.deserialize_read_exact("main", &*data, data.len(), false)
        .map_err(db_error)?;
    conn.pragma_update(None, "temp_store", "MEMORY")
        .map_err(db_error)?;
    db::prepare(conn)
}

fn encode(key: &Key, wrapped: &Wrapped, plain: &[u8]) -> Result<Vec<u8>, String> {
    if plain.len() > LIMIT {
        return Err(LARGE.into());
    }
    let prefix = [MAGIC, wrapped].concat();
    seal_with_prefix(key, &prefix, &prefix, plain)
}

pub(super) fn convert(
    dir: &Path,
    key: &Key,
    from: Option<&Wrapped>,
    to: Option<&Wrapped>,
) -> Result<(), String> {
    let path = dir.join(NAME);
    let mut conn = match from {
        Some(wrapped) => encrypted(dir, key, wrapped)?,
        None => {
            if path.try_exists().map_err(|_| IO)?
                && fs::metadata(&path).map_err(|_| IO)?.len() > LIMIT as u64
            {
                return Err(LARGE.into());
            }
            let conn = db::open(&path)?;
            let mode: String = conn
                .query_row("PRAGMA journal_mode=DELETE", [], |row| row.get(0))
                .map_err(db_error)?;
            if mode != "delete" {
                return Err("Tutup aplikasi lain yang memakai database ini.".into());
            }
            conn
        }
    };
    let check: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(db_error)?;
    if check != "ok" {
        return Err(INVALID.into());
    }
    let data = Zeroizing::new(conn.serialize("main").map_err(db_error)?.to_vec());
    drop(conn);
    for ext in ["-wal", "-shm", "-journal"] {
        if dir
            .join(format!("{NAME}{ext}"))
            .try_exists()
            .map_err(|_| IO)?
        {
            return Err("Tutup aplikasi lain yang memakai database ini.".into());
        }
    }
    match to {
        Some(wrapped) => write_file(&path, &encode(key, wrapped, &data)?),
        None => write_file(&path, &data),
    }
}

pub struct Store {
    pub gate: Mutex<Gate>,
    dir: PathBuf,
}
impl Store {
    pub fn new(dir: PathBuf) -> Result<Self, String> {
        Ok(Self {
            gate: Mutex::new(Gate::new(dir.clone())?),
            dir,
        })
    }
    // Satu penulis termasuk proses lain dan pekerja pengingat.
    pub fn exclusive(&self) -> Result<File, String> {
        let f = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(self.dir.join("session.lock"))
            .map_err(|_| IO)?;
        f.lock().map_err(|_| IO)?;
        Ok(f)
    }
    pub fn allowed(&self) -> bool {
        self.gate.lock().is_ok_and(|mut g| g.allowed())
    }
    pub fn run<T>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<T, String>,
    ) -> Result<(T, bool), String> {
        let _guard = self.exclusive()?;
        let (wrapped, key) = {
            let mut gate = self.gate.lock().map_err(|_| IO)?;
            gate.check_header()?;
            (gate.wrapped, gate.key()?.cloned())
        };
        let mut conn = match (&wrapped, &key) {
            (Some(w), Some(k)) => encrypted(&self.dir, k, w)?,
            (None, None) => db::open(&self.dir.join(NAME))?,
            _ => return Err(LOCKED.into()),
        };
        let value = work(&mut conn)?;
        let changed = conn.total_changes() > 0;
        if let (true, Some(w), Some(k)) = (changed, wrapped, key) {
            let data = conn.serialize("main").map_err(db_error)?;
            write_file(&self.dir.join(NAME), &encode(&k, &w, &data)?)?;
        }
        Ok((value, changed))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::Action;
    #[test]
    fn encrypted_database_persists_only_successful_writes() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        let path = dir.join(NAME);
        let store = Store::new(dir.clone()).unwrap();
        let other = Store::new(dir.clone()).unwrap();
        let pass = "contoh aman 2027";
        store
            .run(|db| {
                db.execute_batch(
                    "CREATE TABLE demo (name TEXT); INSERT INTO demo VALUES ('Contoh simulasi');",
                )
                .unwrap();
                Ok(())
            })
            .unwrap();
        store
            .gate
            .lock()
            .unwrap()
            .run(Action::Enable {
                password: pass.into(),
            })
            .unwrap();
        let initial = fs::read(&path).unwrap();
        assert!(initial.starts_with(MAGIC));
        assert!(!initial.windows(15).any(|w| w == b"Contoh simulasi"));
        assert!(other.run(|_| Ok(())).is_err());
        assert!(store
            .run(|db| {
                db.execute("UPDATE demo SET name='batal'", []).unwrap();
                Err::<(), _>("gagal".into())
            })
            .is_err());
        assert_eq!(initial, fs::read(&path).unwrap());
        store
            .run(|db| {
                assert_eq!(
                    db.query_row("SELECT name FROM demo", [], |r| r.get::<_, String>(0))
                        .unwrap(),
                    "Contoh simulasi"
                );
                assert_eq!(
                    db.query_row("PRAGMA foreign_keys", [], |r| r.get::<_, i64>(0))
                        .unwrap(),
                    1
                );
                db.execute("UPDATE demo SET name='tersimpan'", []).unwrap();
                db.execute("INSERT INTO demo VALUES (zeroblob(32000))", [])
                    .unwrap();
                Ok(())
            })
            .unwrap();
        let store = Store::new(dir.clone()).unwrap();
        assert!(store.run(|_| Ok(())).is_err());
        store
            .gate
            .lock()
            .unwrap()
            .run(Action::Unlock {
                password: pass.into(),
            })
            .unwrap();
        let saved = fs::read(&path).unwrap();
        let mut corrupt = saved.clone();
        *corrupt.last_mut().unwrap() ^= 1;
        fs::write(&path, &corrupt).unwrap();
        assert!(store.run(|_| Ok(())).is_err());
        assert_eq!(corrupt, fs::read(&path).unwrap());
        fs::write(&path, saved).unwrap();
        store
            .gate
            .lock()
            .unwrap()
            .run(Action::Disable {
                password: pass.into(),
            })
            .unwrap();
        let db = db::open(&path).unwrap();
        assert_eq!(
            db.query_row("SELECT name FROM demo WHERE rowid=1", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            "tersimpan"
        );
        assert_eq!(
            db.query_row("SELECT count(*) FROM demo", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            2
        );
        drop(db);
        fs::remove_file(path).unwrap();
        fs::remove_file(dir.join("session.lock")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
