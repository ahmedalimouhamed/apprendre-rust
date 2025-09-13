#[derive(Debug)]
struct Ressource{
    id: u32,
    nom: String,
    est_utilisee: bool
}

struct GestionnaireEmprunts<'a>{
    ressource_empruntee: Option<&'a mut Ressource>,
}

impl<'a> GestionnaireEmprunts<'a>{
    fn new() -> Self{
        GestionnaireEmprunts { 
            ressource_empruntee: None, 
        }
    }

    fn emprunter(&mut self, ressource: &'a mut Ressource) -> Result<(), &'static str>{
        if ressource.est_utilisee{
            return Err("Ressource déjà utilisée");
        }

        ressource.est_utilisee = true;
        self.ressource_empruntee = Some(ressource);
        Ok(())
    }

    fn rendre(&mut self) -> Result<(), &'static str>{
        if let Some(ressource) = self.ressource_empruntee.take(){
            ressource.est_utilisee = false;
            Ok(())
        }else{
            Err("Aucune ressource à rendre")
        }
    }

    fn utiliser(&self) -> Result<(), &'static str>{
        if let Some(ressource) = &self.ressource_empruntee{
            println!("Utilisation de la reource : {}", ressource.nom);
            Ok(())
        }else{
            Err("Aucune ressource empruntée")
        }
    }

}

fn main() {
    let mut ressource = Ressource {
        id: 1,
        nom: String::from("Imprimante"),
        est_utilisee: false,
    };

    let mut gestionnaire = GestionnaireEmprunts::new();

    match gestionnaire.emprunter(&mut ressource){
        Ok(()) => println!("Emprunt réussi"),
        Err(e) => println!("Erreur : {}", e),
    }

    gestionnaire.utiliser().unwrap();

    gestionnaire.rendre().unwrap();

    let mut autre_gestionnaire = GestionnaireEmprunts::new();
    match autre_gestionnaire.emprunter(&mut ressource){
        Ok(()) => println!("Second emprunt réussi"),
        Err(e) => println!("Second emprunt échoué: {}", e),
    }

    autre_gestionnaire.utiliser().unwrap();

    autre_gestionnaire.rendre().unwrap();
}
