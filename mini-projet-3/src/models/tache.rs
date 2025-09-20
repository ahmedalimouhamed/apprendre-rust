use chrono::{DateTime, Local, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum StatutTache{
    A_faire,
    EnCours,
    Terminee,
    Annulee,
}


#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Priorite{
    Basse,
    Normale, 
    Haute,
    Urgente
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tache{
    pub id: u32,
    pub titre: String,
    pub description: Option<String>,
    pub statut: StatutTache,
    pub priorite: Priorite,
    pub date_creation: DateTime<Local>,
    pub date_echeance: Option<NaiveDate>,
    pub projet_id: Option<u32>,
    pub tags: Vec<String>,
}


impl Tache{
    pub fn new(id: u32, titre: String)-> Self{
        Tache {
            id,
            titre,
            description: None,
            statut: StatutTache::A_faire,
            priorite: Priorite::Normale,
            date_creation: Local::now(),
            date_echeance: None,
            projet_id: None,
            tags: Vec::new()
        }
    }

    pub fn est_en_retard(&self) -> bool{
        if let Some(echenace) = self.date_echeance{
            let aujourdhui = Local::now().date_naive();
            aujourdhui > echenace && self.statut != StatutTache::Terminee
        }else{
            false
        }
    }

    
    pub fn avancer_statut(&mut self) ->Result<(), String>{
        self.statut = match self.statut{
            StatutTache::A_faire => StatutTache::EnCours,
            StatutTache::EnCours => StatutTache::Terminee,
            StatutTache::Terminee => return Err("Tache déjà terminée ".to_string()),
            StatutTache::Annulee => return Err("Tache annulée".to_string())
        };

        Ok(())
    }


    pub fn ajouter_tag(&mut self, tag: String){
        if !self.tags.contains(&tag){
            self.tags.push(tag)
        }
    }


    pub fn supprimer_tag(&mut self, tag: &str){
        self.tags.retain(|t| t != tag);
    }
}