mod models;
pub use models::{Livre, Membre, StatutLivre};

use std::collections::HashMap;

pub struct Bibliotheque{
    livres: HashMap<u32, Livre>,
    membres: HashMap<u32, Membre>,
    prochain_id_livre: u32,
    prochain_id_membre: u32
}

impl Bibliotheque{
    pub fn new() -> Self{
        Bibliotheque{
            livres:HashMap::new(),
            membres: HashMap::new(),
            prochain_id_livre: 1,
            prochain_id_membre: 1
        }
    }

    pub fn ajouter_livre(&mut self, titre: String, auteur: String, annee: u16) -> u32{
        let id = self.prochain_id_livre;
        let livre = Livre::new(id, titre, auteur, annee);
        self.livres.insert(id, livre);
        self.prochain_id_livre += 1;
        id
    }

    pub fn obtenir_livre(&self, id: u32) -> Option<&Livre>{
        self.livres.get(&id)
    }

    pub fn obtenir_livres(&self) -> Vec<&Livre>{
        self.livres.values().collect()
    }

    pub fn supprimer_livre(&mut self, id:u32)->Result<Livre, String>{
        if let Some(livre) = self.livres.remove(&id){
            if livre.statut != StatutLivre::Disponible{
                return Err("Impossible de supprimer un livre emprunté ou réservé".to_string());
            }
            Ok(livre)
        }else{
            Err("livre non rouvé".to_string())
        }
    }

    pub fn ajouter_membre(&mut self, nom: String, email: String) -> u32 {
        let id = self.prochain_id_membre;
        let membre = Membre::new(id, nom, email);
        self.membres.insert(id, membre);
        self.prochain_id_membre += 1;
        id
    }

    pub fn obtenir_membre(&self, id: u32) -> Option<&Membre>{
        self.membres.get(&id)
    }

    pub fn obtenir_membres(&self) -> Vec<&Membre>{
        self.membres.values().collect()
    }

    pub fn desactiver_membre(&mut self, id: u32) -> Result<(), String>{
        if let Some(membre) = self.membres.get_mut(&id){
            if !membre.livres_empruntes.is_empty(){
                return Err("Membre a encode des livres empruntés".to_string());
            }
            membre.actif = false;
            Ok(())
        }else{
            Err("Membre non trouvé".to_string())
        }
    }

    pub fn emprunter_livre(&mut self, livre_id: u32, membre_id: u32) -> Result<(), String>{
        let livre = self.livres.get_mut(&livre_id)
            .ok_or("Livre non trouvé")?;

        let membre = self.membres.get_mut(&membre_id)
            .ok_or("Membre non rouvé")?;

        if !membre.peut_emprunter(){
            return Err("Membre ne peut pas emprunter".to_string());
        }


        livre.emprunter(membre_id)?;
        membre.ajouter_livre(livre_id)?;

        Ok(())

    }

    pub fn retourner_livre(&mut self, livre_id:u32) -> Result<(), String>{
        let livre = self.livres.get_mut(&livre_id)
            .ok_or("Livre non trouvé")?;

        let membre_id = livre.emprunte_par
            .ok_or("Livre n'est pas emprunté")?;

        let membre = self.membres.get_mut(&membre_id)
            .ok_or("Membre non trouvé")?;

        livre.retournr()?;
        membre.retirer_livre(livre_id)?;

        Ok(())
    }

    pub fn rechercher_livres_par_titre(&self, titre: &str) -> Vec<&Livre>{
        self.livres.values()
            .filter(|livre| livre.titre.to_lowercase().contains(&titre.to_lowercase()))
            .collect()
    }

    pub fn rechercher_livres_par_auteur(&self, auteur: &str) -> Vec<&Livre>{
        self.livres.values()
            .filter(|livre| livre.auteur.to_lowercase().contains(&auteur.to_lowercase()))
            .collect()
    }

    pub fn livres_empruntes_par_membre(&self, membre_id:u32) -> Vec<&Livre>{
        self.livres.values()
            .filter(|livre| livre.emprunte_par == Some(membre_id))
            .collect()
    }

    pub fn statistiques(&self) -> (usize, usize, usize){
        let total_livres = self.livres.len();
        let livres_empruntes = self.livres.values()
            .filter(|l| matches!(l.statut, StatutLivre::Emprunte))
            .count();
        let membres_actifs = self.membres.values()
            .filter(|m| m.actif)
            .count();

        (total_livres, livres_empruntes, membres_actifs)
    }
}


#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn test_ajout_livre(){
        let mut bib = Bibliotheque::new();
        let id = bib.ajouter_livre("Rust Book".to_string(), "Mozilla".to_string(), 2020);

        assert!(bib.obtenir_livre(id).is_some());
        assert_eq!(bib.obtenir_livre(id).unwrap().titre, "Rust Book");
    }

    #[test]
    fn tes_emprunt_retour(){
        let mut bib = Bibliotheque::new();
        let livre_id = bib.ajouter_livre("Test".to_string(), "Auteur".to_string(), 2020);
        let membre_id = bib.ajouter_membre("Jean".to_string(), "jean@gmail.com".to_string());

        assert!(bib.emprunter_livre(livre_id, membre_id).is_ok());
        assert!(bib.obtenir_livre(livre_id).unwrap().statut == StatutLivre::Emprunte);

        assert!(bib.retourner_livre(livre_id).is_ok());
        assert!(bib.obtenir_livre(livre_id).unwrap().statut == StatutLivre::Disponible)
    }

    #[test]
    fn test_emprunt_double(){
        let mut bib = Bibliotheque::new();
        let livre_id = bib.ajouter_livre("Test".to_string(), "Auteur".to_string(), 2020);
        let membre1_id = bib.ajouter_membre("Jean".to_string(), "jean@test.com".to_string());
        let membre2_id = bib.ajouter_membre("Marie".to_string(), "marie@test.com".to_string());

        assert!(bib.emprunter_livre(livre_id, membre1_id).is_ok());
        assert!(bib.emprunter_livre(livre_id, membre2_id).is_err());
    }

    #[test]
    fn test_recherche(){
        let mut bib = Bibliotheque::new();
        bib.ajouter_livre("Rust Programming".to_string(), "Steve Klabnik".to_string(), 2018);
        bib.ajouter_livre("Systems Programming in Rust".to_string(), "Jim Blandy".to_string(), 2021);

        let resultats = bib.rechercher_livres_par_titre("rust");
        assert_eq!(resultats.len(), 2);

        let resultats = bib.rechercher_livres_par_auteur("Klabnik");
        assert_eq!(resultats.len(), 1)
    }

    #[test]
    fn test_statistiques(){
        let mut bib = Bibliotheque::new();

        let l1 = bib.ajouter_livre("L1".to_string(), "A1".to_string(), 2020);
        let l2 = bib.ajouter_livre("L2".to_string(), "A2".to_string(), 2020);
        let m1 = bib.ajouter_membre("M1".to_string(), "m1@test.com".to_string());

        bib.emprunter_livre(l1, m1).unwrap();

        let (total, empruntes, actifs) = bib.statistiques();

        assert_eq!(total, 2);
        assert_eq!(empruntes, 1);
        assert_eq!(actifs, 1);
    }
}


