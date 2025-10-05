use serde::Deserialize;
use std::{fs::File, io::BufReader};

#[derive(Debug, Deserialize)]
pub struct Uri {
    #[serde(rename = "match")]
    pub match_type: Option<serde_json::Value>,
    pub uri: String,
}

#[derive(Debug, Deserialize)]
pub struct Note {
    pub name: String,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginDetails {
    pub uris: Option<Vec<Uri>>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub totp: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Login {
    pub login: LoginDetails,
    #[serde(rename = "type")]
    pub item_type: u8,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Item {
    Login(Login),
    Note(Note),
}

#[derive(Debug, Deserialize)]
pub struct Folder {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct SecretsExport {
    pub encrypted: bool,
    pub folders: Vec<Folder>,
    pub items: Vec<Item>,
}

pub fn read_secrets_export(file_path: &str) -> Result<SecretsExport, Box<dyn std::error::Error>> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let json: SecretsExport = serde_json::from_reader(reader)?;
    Ok(json)
}
