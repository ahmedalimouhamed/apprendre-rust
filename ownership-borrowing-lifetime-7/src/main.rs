
struct Emprunteur<'a>{
    nom: &'a str,
    ressources_empruntees: Vec<&'a str>
}

struct Bibliotheque<'a>{
    livres: Vec<&'a str>,
    emprunteurs: Vec<Emprunteur<'a>>
}

impl<'a> Bibliotheque<'a>{
    fn new() -> Self{
        Bibliotheque{
            livres: Vec::new(),
            emprunteurs: Vec::new()
        }
    }

    fn ajouter_livre(&mut self, livre: &'a str){
        self.livres.push(livre);
    }

    fn emprunter_livre(&mut self, emprunteur_nom: &'a str, livre: &'a str) -> Result<(), &'static str>{
        if !self.livres.contains(&livre){
            return Err("Livre non disponible");
        }

        for emprunteur in &self.emprunteurs{
            if emprunteur.ressources_empruntees.contains(&livre){
                return Err("Livre déja emprunté");
            }
        }

        if let Some(emprunteur) = self.emprunteurs.iter_mut().find(|e| e.nom == emprunteur_nom){
            emprunteur.ressources_empruntees.push(livre);
        }else{
            self.emprunteurs.push(Emprunteur{
                nom: emprunteur_nom,
                ressources_empruntees: vec![livre]
            });
        }

        Ok(())
    }

    fn rendre_livre(&mut self, emprunteur_nom: &'a str, livre: &'a str) -> Result<(), &'static str>{
        if let Some(emprunteur) = self.emprunteurs.iter_mut().find(|e| e.nom == emprunteur_nom){
            if let Some(pos) = emprunteur.ressources_empruntees.iter().position(|&l| l == livre){
                emprunteur.ressources_empruntees.remove(pos);
                return Ok(());
            }
        }

        Err("Livre emprunté par cet emprunteur")
    }

    fn livres_disponibles(&self)-> Vec<&'a str>{
        let mut empruntes: Vec<&str> = self.emprunteurs
            .iter()
            .flat_map(|e| e.ressources_empruntees.iter().copied())
            .collect();

        self.livres.iter()
            .copied()
            .filter(|livre| !empruntes.contains(livre))
            .collect()
    }
}

fn main() {
    let livre1 = "Rust Programming";
    let livre2 = "The Book";
    let livre3 = "Rust by example";

    let mut bibliotheque = Bibliotheque::new();

    bibliotheque.ajouter_livre(livre1);
    bibliotheque.ajouter_livre(livre2);
    bibliotheque.ajouter_livre(livre3);

    let alice = "Alice";
    let bob = "bob";

    bibliotheque.emprunter_livre(alice, livre1).unwrap();
    bibliotheque.emprunter_livre(bob, livre2).unwrap();

    println!("Livres displinibles : {:?}", bibliotheque.livres_disponibles());

    match bibliotheque.emprunter_livre(alice, livre3){
        Ok(()) => println!("Emprunt réussi"),
        Err(e) => println!("Erreur : {}", e),
    }

    bibliotheque.rendre_livre(alice, livre1).unwrap();
    println!("Après rendu - disponibles : {:?}", bibliotheque.livres_disponibles())
}
