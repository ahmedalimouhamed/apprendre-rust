struct AnalyseurTexte<'a>{
    texte: &'a str,
}

impl<'a> AnalyseurTexte<'a>{
    fn new(texte: &'a str) -> Self{
        AnalyseurTexte{texte}
    }

    fn premier_mot(&self) -> &str {
        self.texte.split_whitespace().next().unwrap_or("")
    }

    fn dernier_mot(&self)->&str{
        self.texte.split_whitespace().last().unwrap_or("")
    }

    fn mots_commencant_par(&self, lettre:char) -> Vec<&str> {
        self.texte.split_whitespace()
            .filter(|mot| mot.starts_with(lettre))
            .collect()
    }

    fn into_string(self) -> String{
        self.texte.to_string()
    }
}

fn main() {
    let texte = String::from("le rust language est excellent pour les systèmes");

    let analyseur = AnalyseurTexte::new(&texte);

    println!("Premier mot : {}", analyseur.premier_mot());
    println!("Dernier mot : {}", analyseur.dernier_mot());

    let mots_avec_l = analyseur.mots_commencant_par('l');
    println!("Mot commençaint par 'l' : {:?}", mots_avec_l);

    println!("Texte original : {}", texte);

    let texe_recupere = analyseur.into_string();
    println!("Texte récupéré : {}", texe_recupere);w
}
