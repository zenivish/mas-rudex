use serde::{Deserialize, Serialize};
use time::{macros::format_description, Date};

#[derive(Serialize, Debug)]
pub struct Semester {
    pub id: String,
    pub label: String,
    pub starts_on: String,
    pub ends_on: String,
    pub time_zone: String,
    pub state: String,
}

#[derive(Deserialize, Debug)]
pub struct SemesterInput {
    pub label: String,
    pub starts_on: String,
    pub ends_on: String,
    pub time_zone: String,
}

impl SemesterInput {
    pub fn validate(&self) -> Result<(), String> {
        let name = self.label.trim();
        if name.is_empty() || name.chars().count() > 80 || name.chars().any(char::is_control) {
            return Err("Nama semester perlu 1 sampai 80 karakter.".into());
        }
        if date(&self.ends_on)? < date(&self.starts_on)? {
            return Err("Tanggal selesai tidak boleh sebelum tanggal mulai.".into());
        }
        if !matches!(
            self.time_zone.as_str(),
            "Asia/Jakarta" | "Asia/Makassar" | "Asia/Jayapura"
        ) {
            return Err("Pilih zona waktu kampus yang tersedia.".into());
        }
        Ok(())
    }
}

pub fn date(s: &str) -> Result<Date, String> {
    Date::parse(s, format_description!("[year]-[month]-[day]"))
        .ok()
        .filter(|d| s.len() == 10 && d.to_string() == s && !s.starts_with("0000"))
        .ok_or_else(|| "Periksa tanggal di formulir.".to_owned())
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Course {
    pub id: Option<String>,
    pub name: String,
    pub code: Option<String>,
    pub section: Option<String>,
    pub credits: Option<i64>,
    pub lecturer_ids: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Lecturer {
    pub id: Option<String>,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Room {
    pub id: Option<String>,
    pub name: String,
    pub building: Option<String>,
}
