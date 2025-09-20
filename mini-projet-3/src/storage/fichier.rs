use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::models::{Tache, Projet};

#[derive(Serialize, Deserialize)]
struct Donnees{
    taches: HashMap<u32, Tache>,
    projets: HashMap<u32, Projet>,
    prochain_id_tache: u32,
    prochain_id_projet: u32,
}

pub struct Storage{
    dossier: String,
}

impl Storage{
    pub fn new(dossier:&str) -> Result<Self, String>{
        if !Path::new(dossier).exists(){
            fs::create_dir_all(dossier)
                .map_err(|e| format!("Erreur création dossier : {}", e))?;
        }

        Ok(Storage{
            dossier: dossier.to_string()
        })
    }

    pub fn charger_donnees(&self) -> Result<(HashMap<u32, Tache>, HashMap<u32, Projet>, u32, u32), String>{
        let chemain = format!("{}/donnees.json", self.dossier);

        if !Path::new(&chemain).exists(){
            return Ok((HashMap::new(), HashMap::new(), 1, 1));
        }

        let contenu = fs::read_to_string(&chemain)
            .map_err(|e| format!("Erreur lecture ficher : {}", e))?;

        let donnees: Donnees = serde_json::from_str(&contenu)
            .map_err(|e| format!("Erreur parsing JSON : {}", e))?; 

        Ok((
            donnees.taches,
            donnees.projets,
            donnees.prochain_id_tache,
            donnees.prochain_id_projet
        ))
    }

    pub fn sauvgarder_donnees(
        &self,
        taches: &HashMap<u32, Tache>,
        projets: &HashMap<u32, Projet>,
        prochain_id_tache: u32,
        prochain_id_projet: u32
    ) -> Result<(), String> {
        let donnees: Donnees = Donnees{
            taches: taches.clone(),
            projets: projets.clone(),
            prochain_id_tache,
            prochain_id_projet
        };

        let contenu = serde_json::to_string_pretty(&donnees)
            .map_err(|e| format!("Erreur sérialization JSON : {}", e))?;

        let chemain = format!("{}/donnees.json", self.dossier);

        fs::write(&chemain, contenu)
            .map_err(|e| format!("Erreur écriture fichier : {}", e))?;

        Ok(())
    }

    pub fn sauvgarder_backup(&self) -> Result<(), String>{
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let chemain_backup = format!("{}/backup_{}.json", self.dossier, timestamp);

        let chemain_principal = format!("{}/donnees.json", self.dossier);
        if Path::new(&chemain_principal).exists(){
            fs::copy(&chemain_principal, &chemain_backup)
                .map_err(|e| format!("Erreur création backup : {}", e))?;
        }

        Ok(())
    }
}