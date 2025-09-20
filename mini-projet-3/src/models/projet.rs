use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Projet{
    pub id: u32,
    pub nom: String,
    pub description: Option<String>,
    pub date_creation: DateTime<Utc>,
    pub date_fin_preuve: Option<DateTime<Utc>>,
    pub actif: bool,
}


impl Projet{
    pub fn new(id: u32, nom: String) -> Self{
        Projet{
            id,
            nom,
            description: None,
            date_creation: Utc::now(),
            date_fin_preuve: None,
            actif: true
        }
    }

    pub fn est_en_retard(&self) -> bool{
        if let Some(fin_preuve) = self.date_fin_preuve{
            Utc::now() > fin_preuve
        }else{
            false
        }
    }
}