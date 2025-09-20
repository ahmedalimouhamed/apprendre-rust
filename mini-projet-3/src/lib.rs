mod models;
mod storage;

pub use models::{Tache, Projet, StatutTache, Priorite};
use storage::Storage;

use std::collections::HashMap;

pub struct GestionnaireTaches{
    taches: HashMap<u32, Tache>,
    projets: HashMap<u32, Projet>,
    prochain_id_tache: u32,
    prochain_id_projet: u32,
    storage: Storage,
}

impl GestionnaireTaches{
    pub fn new() -> Result<Self, String>{
        let storage = Storage::new("data")?;
        let (taches, projets, prochain_id_tache, prochain_id_projet) = storage.charger_donnees()?;

        Ok(GestionnaireTaches { 
            taches, 
            projets, 
            prochain_id_tache, 
            prochain_id_projet, 
            storage 
        })
    }

    pub fn sauvgarder(&self) -> Result<(), String>{
        self.storage.sauvgarder_donnees(
            &self.taches,
            &self.projets,
            self.prochain_id_tache,
            self.prochain_id_projet
        )
    }

    pub fn creer_tache(&mut self, titre: String) -> u32{
        let id = self.prochain_id_tache;
        let tache = Tache::new(id, titre);
        self.taches.insert(id, tache);
        self.prochain_id_projet += 1;
        id
    }

    pub fn obtenir_tache(&self, id: u32) -> Option<&Tache>{
        self.taches.get(&id)
    }

    pub fn obtenir_tache_mut(&mut self, id: u32) -> Option<&mut Tache>{
        self.taches.get_mut(&id)
    }

    pub fn obtenir_toutes_taches(&self) -> Vec<&Tache>{
        self.taches.values().collect()
    }

    pub fn supprimer_tache(&mut self, id:u32) -> Result<Tache, String>{
        self.taches.remove(&id)
            .ok_or_else(|| "Tache non trouvée".to_string()) 
    }

    pub fn mettre_a_jour_tache<F>(&mut self, id: u32, update_fn: F) -> Result<(), String> where F: FnOnce(&mut Tache) -> Result<(), String> {
        let tache = self.taches.get_mut(&id)
            .ok_or_else(|| "Tache non trouvée".to_string())?;

        update_fn(tache)
    }

    pub fn creer_projet(&mut self, nom: String) -> u32{
        let id = self.prochain_id_projet;
        let projet = Projet::new(id, nom);
        self.projets.insert(id, projet);
        self.prochain_id_projet += 1;

        id
    }

    pub fn obtenir_projet(&self, id:u32) -> Option<&Projet>{
        self.projets.get(&id)
    }

    pub fn obtenir_tous_projets(&self) -> Vec<&Projet>{
        self.projets.values().collect()
    }

    pub fn taches_par_statut(&self, statut: StatutTache) -> Vec<&Tache>{
        self.taches.values()
            .filter(|t| t.statut == statut)
            .collect()
    }

    pub fn taches_par_projet(&self, projet_id: u32) -> Vec<&Tache>{
        self.taches.values()
            .filter(|t| t.projet_id == Some(projet_id))
            .collect()
    }

    pub fn taches_par_tag(&self, tag:&str) -> Vec<&Tache>{
        self.taches.values()
            .filter(|t| t.tags.iter().any(|t| t == tag))
            .collect()
    }

    pub fn taches_en_retard(&self) -> Vec<&Tache>{
        self.taches.values()
            .filter(|t| t.est_en_retard())
            .collect()
    }

    pub fn taches_par_priorite(&self, priorite: Priorite) -> Vec<&Tache>{
        self.taches.values()
            .filter(|t| t.priorite == priorite)
            .collect()
    }

    
    pub fn statistiques(&self) -> (usize, usize, usize, usize){
        let total = self.taches.len();
        let a_faire = self.taches_par_statut(StatutTache::A_faire).len();
        let en_cours = self.taches_par_statut(StatutTache::EnCours).len();
        let terminees = self.taches_par_statut(StatutTache::Terminee).len();

        (total, a_faire, en_cours, terminees)
    }


    pub fn progression_globale(&self) -> f64{
        let (total, _, _, terminee) = self.statistiques();

        if total > 0{
            (terminee as f64 / total as f64) * 100.0
        }else{
            0.0
        }
    }

}



