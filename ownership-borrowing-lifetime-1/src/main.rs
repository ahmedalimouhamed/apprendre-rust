struct GestionnaireTextes{
    textes: Vec<String>
}

impl GestionnaireTextes{
    fn new() -> Self{
        GestionnaireTextes{textes: Vec::new()}
    }

    fn ajouter_texte(&mut self, texte: String){
        self.textes.push(texte);
    }

    fn obtenir_texte(&self, index: usize) -> Option<&String>{
        self.textes.get(index)
    }

    fn retirer_texte(&mut self, index: usize) -> Option<String>{
        if index < self.textes.len(){
            Some(self.textes.remove(index))
        }else{
            None
        }
    }

    fn modifier_texte(&mut self, index: usize, nouveau_texte: String) -> Result<(), &'static str>{
        if let Some(texte) = self.textes.get_mut(index){
            *texte = nouveau_texte;
            Ok(())
        }else{
            Err("Index invalide")
        }
    }
}


fn main() {
    let mut gestionnaire = GestionnaireTextes::new();
    gestionnaire.ajouter_texte(String::from("Premier texte"));
    gestionnaire.ajouter_texte(String::from("Deuxième texte"));

    if let Some(texte) = gestionnaire.obtenir_texte(0){
        println!("Texte 0 : {}", texte);
    }

    gestionnaire.modifier_texte(1, String::from("Texte modifié")).unwrap();

    let texte_retire = gestionnaire.retirer_texte(0).unwrap();
    println!("Texte retiré : {}", texte_retire);

    println!("Peut etre réutilisé : {}", texte_retire);

}
