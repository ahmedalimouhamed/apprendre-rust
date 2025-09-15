
#[derive(Debug, Clone, PartialEq)]
pub enum StatutLivre {
    Disponible,
    Emprunte,
    Reserve,
}

#[derive(Debug, Clone)]
pub struct Livre{
    pub id: u32,
    pub titre: String,
    pub auteur: String,
    pub annee: u16,
    pub statut: StatutLivre,
    pub emprunte_par: Option<u32>
}

impl Livre{
    pub fn new(id: u32, titre: String, auteur: String, annee:u16) -> Self{
        Livre{
            id,
            titre,
            auteur,
            annee,
            statut: StatutLivre::Disponible,
            emprunte_par: None
        }
    }

    pub fn emprunter(&mut self, membre_id:u32) -> Result<(), String>{
        if self.statut != StatutLivre::Disponible{
            return Err("Livre non disponible".to_string());
        }

        self.statut = StatutLivre::Emprunte;
        self.emprunte_par = Some(membre_id);
        Ok(())
    }

    pub fn retournr(&mut self) -> Result<(), String>{
        if self.statut != StatutLivre::Emprunte{
            return Err("Livre non emprunté".to_string());
        }

        self.statut = StatutLivre::Disponible;
        self.emprunte_par = None;
        Ok(())
    }

    pub fn reserver(&mut self) -> Result<(), String>{
        if self.statut != StatutLivre::Disponible{
            return Err("Livre non disponible".to_string());
        }

        self.statut = StatutLivre::Reserve;
        Ok(())
    }
}
