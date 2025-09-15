struct Document<'a>{
    titre: &'a str,
    contenu: &'a str,
    auteur: &'a str
}

impl<'a> Document<'a>{
    fn new(titre: &'a str, contenu:&'a str, auteur:&'a str)-> Self{
        Document{
            titre,
            contenu,
            auteur
        }
    }

    fn extraire_resume(&self, longeur:usize) -> &str{
        if self.contenu.len() <= longeur{
            self.contenu
        }else{
            &self.contenu[..longeur]
        }
    }

    fn concatener_titres(&self, autre:&Document<'a>) -> String{
        format!("{} | {}", self.titre, autre.titre )
    }
}


fn main() {
    let titre = "Apprendre Rust";
    let contenu ="rust est un language de programmation système moderne concentre sur la sécurité, la vitesse et la parallélisme.";
    let auteur = "Alice";

    let doc = Document::new(titre, contenu, auteur);

    println!("Titre : {}", doc.titre);
    println!("Résumé : {}", doc.extraire_resume(20));

    let autre_doc = Document::new("Advanced Rust", "les lifetimes...", "Bob");
    println!("Titre combinés : {}", doc.concatener_titres(&autre_doc));
}
