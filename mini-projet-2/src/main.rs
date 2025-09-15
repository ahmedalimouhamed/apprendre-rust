use bibliotheque::Bibliotheque;
use std::io;

fn main() {
    let mut bibliotheque = Bibliotheque::new();

    charger_donnees_demo(&mut bibliotheque);

    loop{
        afficher_menu();

        let choix = lire_input("Votre choix : ");

        match choix.trim(){
            "1" => ajouter_livre(&mut bibliotheque),
            "2" => lister_livres(&bibliotheque),
            "3" => ajouter_membre(&mut bibliotheque),
            "4" => lister_membres(&bibliotheque),
            "5" => emprunter_livre(&mut bibliotheque),
            "6" => retourner_livre(&mut bibliotheque),
            "7" => rechercher_livres(&bibliotheque),
            "8" => afficher_statistiques(&bibliotheque),
             
            "9" => {
                println!("Au revoir");
                break;
            }
            _ => println!("Choix invalid !")
        }
    }

}

fn afficher_menu(){
    println!("\n=== bibliothèque ===");
    println!("1. Ajouter un livre");
    println!("2. lister tous les livres");
    println!("3. Ajouter un membre");
    println!("4. Lister tous les membres");
    println!("5. Emprunter un livre");
    println!("6. Retourner un livre");
    println!("7. Rechercher des livres");
    println!("8. Statistiques");
    println!("9. Quitter");
    println!("======================");
}

fn lire_input(prompt: &str) -> String{
    print!("{}", prompt);
    io::Write::flush(&mut io::stdout()).unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn lire_input_u32(prompt: &str) -> Result<u32, String>{
    let input = lire_input(prompt);
    input.parse().map_err(|_| "Nombre invalide".to_string())
}

fn charger_donnees_demo(bib: &mut Bibliotheque){
    bib.ajouter_livre("The Rust programming Language".to_string(), "Steve Klabnk".to_string(), 2018);
    bib.ajouter_livre("Programming Rust".to_string(), "Jim Blandy".to_string(), 2021);
    bib.ajouter_livre("Rust in Action".to_string(), "Tim McNamara".to_string(), 2021);

    bib.ajouter_membre("Alice Dupont".to_string(), "alice@gmail.com".to_string());
    bib.ajouter_membre("Bob martin".to_string(), "bob@gmail.com".to_string());
}

fn ajouter_livre(bib: &mut Bibliotheque){
    println!("\n--- Ajouter un livre ---");

    let titre = lire_input("Titre : ");
    let auteur = lire_input("Auteur : ");
    let annee_str = lire_input("Année : ");

    let annee: u16 = match annee_str.parse(){
        Ok(a) => a,
        Err(_)=> {
            println!("Année invalide!");
            return;
        }
    };

    let id = bib.ajouter_livre(titre, auteur, annee);
    println!("Livre ajouté avec ID : {}", id);
}

fn lister_livres(bib: &Bibliotheque){
    println!("\n--- Liste des livres ---");

    let livres = bib.obtenir_livres();

    if livres.is_empty(){
        println!("Aucun livre dans la bibliotheque.");
    }else{
        for livre in livres{
            let statut = match livre.statut{
                bibliotheque::StatutLivre::Disponible => "Disponible",
                bibliotheque::StatutLivre::Emprunte => "Empruné",
                bibliotheque::StatutLivre::Reserve => "Reservé",
            };

            println!("ID : {} | {} par {} ({}) - {}", livre.id, livre.titre, livre.auteur, livre.annee, statut);
        }
    }
}
/* 
fn afficher_statistiques(bib: &Bibliotheque){
    println!("\n--- Statistiques ---");

    let (total_livres, livres_empruntes, membres_actifs) = bib.statistiques();

    println!("Total livres : {}", total_livres);
    println!("Livres empruntés : {}", livres_empruntes);
    println!("Memres actifs : {}", membres_actifs);

    let pourcentage_emprunt = if total_livres > 0{
        (livres_empruntes as f32 / total_livres as f32) * 100.0
    }else{
        0.0
    };

    println!("Taux d'eprunt : {:.1}%", pourcentage_emprunt);
}
*/
fn ajouter_membre(bib: &mut Bibliotheque){
    println!("\n--- Ajouter Un Membre ---");

    let nom = lire_input("Titre : ");
    let email = lire_input("Auteur : ");
   
   let id = bib.ajouter_membre(nom, email);
   println!("Membre ajouté avec l'ID : {}", id);
}

fn lister_membres(bib: &Bibliotheque){
    println!("\n--- Liste des membres ---");

    let membres = bib.obtenir_membres();

    if membres.is_empty(){
        println!("Aucun membre inscrit.");
    }else{
        for membre in membres{
            let statut= if membre.actif{ "Actif"} else{"Inactif"};
            println!("ID : {} | Nom: {} | Email : {} | Statut : {}", membre.id, membre.nom, membre.email, statut);
        }
    }
}

fn emprunter_livre(bib: &mut Bibliotheque){
    println!("\n--- Emprunter un livre ---");

    let livre_id = match lire_input_u32("Id du livre: "){
        Ok(id) => id,
        Err(e) => {
            println!("X {}", e);
            return;
        }
    };

    let membre_id = match lire_input_u32("ID du membre : " ){
        Ok(id) => id,
        Err(e) => {
            println!("X {}", e);
            return;
        }
    };

    match bib.emprunter_livre(livre_id, membre_id){
        Ok(()) => {
            println!("Livre {} emprunté par le membre {}", livre_id, membre_id);

            if let Some(livre) = bib.obtenir_livre(livre_id){
                if let Some(membre) = bib.obtenir_membre(membre_id){
                    println!("{} - {}", livre.titre, membre.nom);
                }
            }
        }

        Err(e)=> println!("X Erreur : {}", e)
    }

}

fn retourner_livre(bib: &mut Bibliotheque){
    println!("\n--- Retourner un livre ---");

    let livre_id = match lire_input_u32("ID du livre à retourner : "){
        Ok(id) => id,
        Err(e) => {
            println!("X {}", e);
            return;
        }
    };

    match bib.retourner_livre(livre_id){
        Ok(()) => {
            println!("Livre {} retourné avec succès", livre_id);

            if let Some(livre) = bib.obtenir_livre(livre_id){
                println!("{} est maintenant disponible ", livre.titre);
            }
        }

        Err(e) => println!("X Erreur : {}", e)
    }
}

fn rechercher_livres(bib:&Bibliotheque){
    println!("\n--- Recherche des livres ---");
    println!("1. par titre");
    println!("2. par ateur");
    println!("3. par statut");

    let choix = lire_input("votre choix : ");

    match choix.trim(){
        "1" => {
            let terme = lire_input("terme de recherche : ");
            if terme.is_empty(){
                println!("X Terme de recherche vide !");
                return;
            }

            let resultats = bib.rechercher_livres_par_titre(&terme);
            afficher_resultats_recherche(resultats, &format!("titre '{}'", terme));
        }

        "2" => {
            let terme = lire_input("Terme de recherche : ");
            if terme.is_empty(){
                println!("X Terme de recherche vide!");
                return;
            }

            let resultats = bib.rechercher_livres_par_auteur(&terme);
            afficher_resultats_recherche(resultats, &format!("auteur '{}'", terme));
        }

        "3" => {
            println!("1. Disponibles");
            println!("2. Empruntés");
            println!("3. Réservés");

            let choix_statut = lire_input("Statut : ");
            let resultats: Vec<&bibliotheque::Livre> = match choix_statut.trim() {
                "1" => bib.obtenir_livres()
                    .iter()
                    .filter(|l| matches!(l.statut, bibliotheque::StatutLivre::Disponible))
                    .map(|l| *l) // *l = déréférencer un &&Livre en &Livre
                    .collect(),
                "2" => bib.obtenir_livres()
                    .iter()
                    .filter(|l| matches!(l.statut, bibliotheque::StatutLivre::Emprunte))
                    .map(|l| *l)
                    .collect(),
                "3" => bib.obtenir_livres()
                    .iter()
                    .filter(|l| matches!(l.statut, bibliotheque::StatutLivre::Reserve))
                    .map(|l| *l)
                    .collect(),
                _ => {
                    println!("X choix invalide ! ");
                    return;
                }
            };


            let statut_str = match choix_statut.trim(){
                "1" => "disponibles",
                "2" => "empruntés",
                "3" => "réservés",
                _ => "inconnu",
            };

            afficher_resultats_recherche(resultats, &format!("statut '{}'", statut_str));
        }
        _ => println!("X choix invalide ! ")
    }
}

fn afficher_resultats_recherche(livres: Vec<&bibliotheque::Livre>, critere: &str){
    println!("\n--- Résltats pour {} ---", critere.to_uppercase());

    if livres.is_empty(){
        println!("Aucun livre trouvé");
        return;
    }

    println!("{} livre(s) trouvé(s)", livres.len());

    for livre in livres{
        let statut = match livre.statut{
            bibliotheque::StatutLivre::Disponible => "Disponible",
            bibliotheque::StatutLivre::Emprunte => "Emprunté",
            bibliotheque::StatutLivre::Reserve => "Réservé",
        };

        println!("* {} par {} ({}) - {}", livre.titre, livre.auteur, livre.annee, statut);
    }
}


fn afficher_statistiques(bib: &Bibliotheque){
    println!("\n--- Statistiques ---");

    let (total_livres, livres_empruntes, membres_actifs) = bib.statistiques();
    let total_membres = bib.obtenir_membres().len();

    println!("Livres");
    println!("  Total : {}", total_livres);
    println!("  Emprunés : {}", livres_empruntes);
    println!("  disponibles : {}", total_livres - livres_empruntes);

    let pourcentage_emprunt = if total_livres > 0{
        (livres_empruntes as f32 / total_livres as f32) * 100.0
    }else{
        0.0
    };

    println!("  Taux d'emprunt : {:.1}%", pourcentage_emprunt);
    println!("\nMembres");
    println!("  Total : {}", total_membres);
    println!("  Actifs : {}", membres_actifs);
    println!("  Inactifs : {} ", total_livres - membres_actifs);

    let membres_avec_livres = bib.obtenir_membres().iter()
        .filter(|m| !m.livres_empruntes.is_empty())
        .count();

    println!("  Membres avec emprunts : {}", membres_avec_livres);
    let total_emprunts:usize = bib.obtenir_membres().iter()
        .map(|m| m.livres_empruntes.len())
        .sum();

    let moyenne_emprunts = if membres_actifs > 0 {
        total_emprunts as f32 / membres_actifs as f32
    }else{
        0.0
    };

    println!("  Emprunts moyens par membre : {:.1}", moyenne_emprunts);

}


fn truncate(s: &str, max_length: usize) -> String{
    if s.len() <= max_length{
        s.to_string()
    }else{
        format!("{}...", &s[..max_length - 3])
    }
}
