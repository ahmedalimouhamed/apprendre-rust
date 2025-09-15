#[derive(Debug, Clone)]
pub struct Membre{
    pub id: u32,
    pub nom: String,
    pub email: String,
    pub livres_empruntes: Vec<u32>,
    pub actif: bool
}

impl Membre{
    pub fn new(id: u32, nom: String, email: String) -> Self{
        Membre{
            id,
            nom, 
            email,
            livres_empruntes: Vec::new(),
            actif: true
        }
    }

    pub fn peut_emprunter(&self) -> bool{
        self.actif && self.livres_empruntes.len() < 5
    }

    pub fn ajouter_livre(&mut self, livre_id: u32) -> Result<(), String>{
        if !self.peut_emprunter(){
            return Err("Membre ne peut pas emprunter".to_string());
        }

        if self.livres_empruntes.contains(&livre_id){
            return Err("Livre déjà emprunté".to_string());
        }

        self.livres_empruntes.push(livre_id);
        Ok(())
    }

    pub fn retirer_livre(&mut self, livre_id:u32) -> Result<(), String>{
        if let Some(pos) = self.livres_empruntes.iter().position(|&id| id == livre_id){
            self.livres_empruntes.remove(pos);
            Ok(())
        }else{
            Err("Livre non emprunté par ce membre".to_string())
        }
    }
}
