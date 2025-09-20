
use mgmt_tasks::{
    GestionnaireTaches,
    StatutTache,
    Priorite,
    Tache
};

use chrono::{NaiveDate};
use std::{io};

fn main() -> Result<(), String> {
    let mut gestionnaire = GestionnaireTaches::new()?;
    println!("Gestionnaire e taches chargé : ");

    let result = run(&mut gestionnaire);

    gestionnaire.sauvgarder()?;
    println!("Données sauvgardées");

    result
}

fn run(gestionnaire: &mut GestionnaireTaches) -> Result<(), String>{
    loop{
        afficher_menu_principal();

        let choix = lire_input("votre choix : ");

        match choix.trim(){
            "1" => gerer_taches(gestionnaire)?,
            "2" => gerer_projets(gestionnaire)?,
            "3" => afficher_tableau_bord(gestionnaire),
            "4" => rechercher_taches(gestionnaire),
            "5" => {
                gestionnaire.sauvgarder()?;
                println!("Données sauvegardées");
            }
            "6" => {
                println!("Au revoire");
                break;
            }
            _ => println!("X choix invalide !")
        }
    }

    Ok(())
}

fn afficher_menu_principal(){
    println!("\n Gestionnaire de taches");
    println!("1. gérer les taches");
    println!("2. Gérer les projets");
    println!("3. Tableau de bord");
    println!("4. Rechercher");
    println!("5. suvgarder");
    println!("6. Quitter");
    println!("{}", "=".repeat(30));
}

fn gerer_taches(gestionnaire: &mut GestionnaireTaches) -> Result<(), String>{
    loop{
        println!("\n Gestion des tches");
        println!("1. Lister les tĉhes");
        println!("2. Créer une tâche");
        println!("3. Modifier une tâche");
        println!("4. Supprimer une tâche");

        let choix = lire_input("Votre choix : ");

        match choix.trim(){
            "1" => lister_taches(gestionnaire),
            "2" => creer_tache(gestionnaire),
            "3" => modifier_tache(gestionnaire)?,
            "4" => supprimer_tache(gestionnaire)?,
            "5" => avancer_statut_tache(gestionnaire)?,
            "6" => break,
            _ => println!("X choix invalide ! "),
        }
    }

    Ok(())
}

fn lister_taches(gestionnaire: &GestionnaireTaches){
    println!("\nListe des tches");

    let filtres = [
        ("Toutes", gestionnaire.obtenir_toutes_taches()),
        ("A faire", gestionnaire.taches_par_statut(StatutTache::A_faire)),
        ("En Cours", gestionnaire.taches_par_statut(StatutTache::EnCours)),
        ("terminées", gestionnaire.taches_par_statut(StatutTache::Terminee)),
        ("En retard", gestionnaire.taches_en_retard())
    ];

    for(nom, taches) in filtres{
        println!("\n{} ({}) : ", nom, taches.len());
        if taches.is_empty(){
            println!("  Aucune Tâche");
        }else{
            for tache in taches{
                afficher_tache_resume(tache);
            }
        }
    }
}

fn afficher_tache_resume(tache: &Tache){
    let statut = match tache.statut{
        StatutTache::A_faire => "A faire",
        StatutTache::EnCours => "En cours",
        StatutTache::Terminee => "terminée",
        StatutTache::Annulee => "annulee"
    };

    let priorite = match tache.priorite{
        Priorite::Basse => "basse",
        Priorite::Normale => "normale",
        Priorite::Haute => "haute",
        Priorite::Urgente => "urgent"
    };

    let retard = if tache.est_en_retard(){"Retard"}else{""};
    println!("  {} {} {} {}{}", statut, priorite, tache.titre, tache.id, retard);

    if let Some(desc) = &tache.description{
        if !desc.is_empty(){
            println!("  _ {}",truncate(desc, 50));
        }
    }

    if let Some(echeance) = tache.date_echeance{
        println!("  _ {}", echeance);
    }

    if !tache.tags.is_empty(){
        println!("  _ {}", tache.tags.join(", "));
    }
}


fn afficher_tache_complet(tache:&Tache){
    println!("\n Détails de la tache {}", tache.id);
    println!("Titre : {}", tache.titre);

    if let Some(desc) = &tache.description{
        println!("Description: {}", desc);
    }

    println!("Statut : {}",match tache.statut{
        StatutTache::A_faire => "A faire",
        StatutTache::EnCours => "En cours",
        StatutTache::Terminee => "Terminée",
        StatutTache::Annulee => "Annulée"
    });

    println!("Priorité : {}", match tache.priorite{
        Priorite::Basse => "Basse",
        Priorite::Normale => "Normale",
        Priorite::Haute => "Haute",
        Priorite::Urgente => "Urgente"
    });

    println!("créée le : {}", tache.date_creation.format("%Y-%M-%d %H:%M"));

    if let Some(echeance) = tache.date_echeance{
        let retard = if tache.est_en_retard(){"En Retard"} else {""};
        println!("Echeance : {} {}", echeance, retard);
    }

    if !tache.tags.is_empty(){
        println!("Tags: {}", tache.tags.join(", "));
    }

    if let Some(projet_id) = tache.projet_id{
        println!("Projet ID : {}", projet_id)
    }
}

fn creer_tache(gestionnaire: &mut GestionnaireTaches){
    println!("\n + création d'une tache");

    let titre = lire_input("itre : ");
    if titre.is_empty(){
        println!("X Le titre ne peut pas être vide ! ");
        return;
    }

    let id = gestionnaire.creer_tache(titre);
    let description = lire_input("Description (optionnel) : ");
    if !description.is_empty(){
        gestionnaire.mettre_a_jour_tache(id, |t|{
            t.description = Some(description);
            Ok(())
        }).unwrap();
    }

    let echeance = lire_input("Date écheance (YYYY-MM-DD, optionnel) : ");

    if echeance.is_empty(){
        if let Ok(date) = NaiveDate::parse_from_str(&echeance, "%Y-%m-%d"){
            gestionnaire.mettre_a_jour_tache(id, |t|{
                t.date_echeance = Some(date);
                Ok(())
            }).unwrap();
        }else{
            println!("X format de date invalide ! ")
        }
    }

    println!("tache créé avec l'id: {}", id);
}


fn modifier_tache(gestionnaire: &mut GestionnaireTaches) -> Result<(), String>{
    println!("\n--- Modification d'une tache ---");

    let id = lire_input_u32("ID de la tache à modifier : ")?;

    let tache = match gestionnaire.obtenir_tache(id){
        Some(t) => t,
        None => {
            println!("X Tache non trouvée !");
            return Ok(());
        }
    };


    afficher_tache_complet(tache);

    println!("\nQue voulez-vous modifier ? ");
    println!("1. Titre");
    println!("2. Description");
    println!("3. Priorité");
    println!("4. date d'échéance");
    println!("5. Projet");
    println!("6. Annuler");

    let choix = lire_input("Votre choix : ");

    match choix.trim(){
        "1" => {
            let nouveau_titre = lire_input("Nouveau titre : ");
            if !nouveau_titre.is_empty(){
                gestionnaire.mettre_a_jour_tache(id, |t| {
                    t.titre = nouveau_titre;
                    Ok(())
                })?;

                println!("Titre modifié");
            }
        }
        "2" => {
            let nouvelle_desc = lire_input("Nouvelle description");
            gestionnaire.mettre_a_jour_tache(id, |t| {
                t.description = if nouvelle_desc.is_empty(){
                    None
                }else{
                    Some(nouvelle_desc)
                };
                Ok(())
            })?;
            println!("Description modifiée");
        }
        "3" => {
            println!("Nouvelle priorité : ");
            println!("1. Basse");
            println!("2.Normale");
            println!("3. Haute");
            println!("4. Urgente");

            let choix_priorite = lire_input("Choix (1-4) : ");

            let priorite = match choix_priorite.trim(){
                "1" => Priorite::Basse,
                "2" => Priorite::Normale,
                "3" => Priorite::Haute,
                "4" => Priorite::Urgente,
                _ => {
                    println!("X choix invalide");
                    return Ok(());
                }
            };

            gestionnaire.mettre_a_jour_tache(id, |t| {
                t.priorite = priorite;
                Ok(())
            })?;

            println!("Priorité modifiée");
        }

        "4" => {
            let nouvelle_echeance = lire_input("Nouvelle date échéance (YYYY-MM-DD, vide pour supprimer)");
            gestionnaire.mettre_a_jour_tache(id, |t|{
                if nouvelle_echeance.is_empty(){
                    t.date_echeance = None;
                }else if let Ok(date) = NaiveDate::parse_from_str(&nouvelle_echeance, "%Y-%m-%d"){
                    t.date_echeance = Some(date)
                }else{
                    return Err("Format de date invalide".to_string());
                }
                Ok(())
            })?;
            println!("Date d'échéance modifiée");
        }

        "5" => {
            let nouveau_projet = lire_input("ID du projer (vide pour aucun): ");
            gestionnaire.mettre_a_jour_tache(id, |t|{
                if nouveau_projet.is_empty(){
                    t.projet_id = None;
                }else if let Ok(projet_id) = nouveau_projet.parse::<u32>(){
                    t.projet_id = Some(projet_id);
                }else{
                    return Err("ID de projer invalide".to_string());
                }
                Ok(())
            })?;
            println!("projet modifié");
        }

        "6" => println!("Modification annulée"),
        _ => println!("X choix invalide")
    }

    Ok(())
}

fn supprimer_tache(gestionnaire: &mut GestionnaireTaches) -> Result<(), String>{
    println!("\nSupprimer d'une tache");

    let id = lire_input_u32("ID de la tache à supprimer : ")?;

    let tache = match gestionnaire.obtenir_tache(id){
        Some(t) => t,
        None => {
            println!("X Tâche non trouvée!");
            return Ok(());
        }
    };

    afficher_tache_resume(tache);

    let confirmation = lire_input("Êtes-vous sûr? (o/N): ");

    if confirmation.to_lowercase() == "o" || confirmation.to_lowercase() == "oui"{
        let tache_supprimee = gestionnaire.supprimer_tache(id)?;
        println!(" Tache supprimée : {}", tache_supprimee.titre);
    }else{
        println!("X suppression annulée");
    }

    Ok(())
}

fn avancer_statut_tache(gestionnaire: &mut GestionnaireTaches) -> Result<(), String>{
    println!("\n Avancer le statut d'une tache");

    let id = lire_input_u32("ID de la tâche")?;

    let tache = match gestionnaire.obtenir_tache(id){
        Some(t) => t,
        None => {
            println!("X Tache non trouvée");
            return Ok(());
        }
    };

    afficher_tache_resume(tache);

    let nouveau_status = match tache.statut{
        StatutTache::A_faire => "En cours",
        StatutTache::EnCours => "Terminée",
        StatutTache::Terminee => {
            println!("X La tache est déja terminée !");
            return Ok(());
        },
        StatutTache::Annulee => {
            println!("X La tache est annulée !");
            return Ok(());
        }
    };

    let confirmation = lire_input(&format!("Avencer vers '{}' ? (o/N): ", nouveau_status));

    if confirmation.to_lowercase() == "o" || confirmation.to_lowercase() == "oui"{
        gestionnaire.mettre_a_jour_tache(id, |t|{
            t.avancer_statut()?;
            Ok(())
        })?;
        println!("Statut modifié : {}", nouveau_status);
    }else{
        println!("X modification annulée");
    }

    Ok(())
} 

fn gerer_projets(gestionnaire: &mut GestionnaireTaches) -> Result<(), String>{
    loop{
        println!("\nGestion des projets");
        println!("1. Lister les projets");
        println!("2. Gérer un projet");
        println!("3. voir les détails d'un projet");
        println!("4. supprimer un projet");
        println!("5. Retour au menu principal");

        let choix = lire_input("Votre choix: ");

        match choix.trim(){
            "1" => lister_projets(gestionnaire),
            "2" => creer_projet(gestionnaire),
            "3" => voir_details_projet(gestionnaire)?,
            "4" => supprimer_projet(gestionnaire)?,
            "5" => break,
            _ => println!("X chix invalide!")
        }
    }

    Ok(())
}

fn lister_projets(gestionnaire: &GestionnaireTaches){
    println!("\n Liste des projets");

    let projets = gestionnaire.obtenir_tous_projets();

    if projets.is_empty(){
        println!("Aucun projet");
        return;
    }

    for projet in projets {
        let retard = if projet.est_en_retard(){"Retard"} else {""};
        let statut = if projet.actif{"Actif"}else{"Inactif"};

        println!("{} {} - {}{}", statut, projet.nom, projet.id, retard);

        if let Some(desc) = &projet.description{
            println!(" {}", truncate(desc, 50));

        }

        if let Some(date_fin) = &projet.date_fin_preuve{
            println!("Fin prévue : {}", date_fin.format("%Y-%m-%d"));

        }
        
        let taches_projet = gestionnaire.taches_par_projet(projet.id);
        println!("{} tache(s) associée(s)", taches_projet.len());
    }
}

fn creer_projet(gestionnaire: &mut GestionnaireTaches){
    println!("\n création d'un projet");
    let nom = lire_input("Nom du projet: ");
    if nom.is_empty(){
        println!("X le nom ne peut pas être vide");
        return;
    }

    let id = gestionnaire.creer_projet(nom);

    let description = lire_input("Description (optionnel): ");
    if !description.is_empty(){
        println!("Modification des projets non implémentée dans cette version");
    }

    println!("Projet créé avec l'id : {}", id);
}

fn voir_details_projet(gestionnaire: &GestionnaireTaches) -> Result<(), String>{
    println!("\n Détails d'un projet");
    let id = lire_input_u32("ID du projet : ")?;

    let projet = match gestionnaire.obtenir_projet(id){
        Some(p) => p,
        None => {
            println!("X Projet non trouvé !");
            return Ok(())
        }
    };

    println!("\nProjer : {}", projet.nom);
    println!("ID: {}", projet.id);
    println!("Statut : {}", if projet.actif {"Actif"} else {"Inactif"});
    println!("Créé le : {}", projet.date_creation.format("%Y-%m-%d"));

    if let Some(desc) = &projet.description{
        println!("Description : {}", desc);
    }

    if let Some(date_fin) = projet.date_fin_preuve{
        let retard = if projet.est_en_retard(){"En retard"} else {""};
        println!("Fin prévue: {}{}", date_fin.format("%Y-%m-%d"), retard);
    }

    let taches_projet = gestionnaire.taches_par_projet(id);
    println!("\nTaches du projet ({}): ", taches_projet.len());

    if taches_projet.is_empty(){
        println!("Aucune tache dans ce projet");
    }else{
        for tache in taches_projet{
            afficher_tache_resume(tache);
        }
    }

    Ok(())
}

fn supprimer_projet(gestionnaire: &GestionnaireTaches) -> Result<(), String>{
    println!("\n Supression d'un projet");
    let id = lire_input_u32("ID du projet à supprimer : ")?;

    let taches_projet = gestionnaire.taches_par_projet(id);
    if !taches_projet.is_empty(){
        println!("X Impossible d supprimer le projet : {} tache(s) associée(s)", taches_projet.len());
        println!("veuillez d'abord réaffecter ou supprimer les taches");
        return Ok(())
    }

    let confirmation = lire_input("Êtes-vous sûr ? (o/N): ");
    if confirmation.to_lowercase() == "o" || confirmation.to_lowercase() == "oui"{
        println!("suppression ds projets non implémentée dans cete vesion");
        println!("le projet serait supprimé ici");
    }else{
        println!("X suppression annulée");
    }

    Ok(())
}


fn afficher_tableau_bord(gestionnaire: &GestionnaireTaches){
    println!("\nTableau de bord");

    let (total, a_faire, en_cours, terminees) = gestionnaire.statistiques();
    let progression = gestionnaire.progression_globale();

    println!("Progression Globale : {:.1}%", progression);
    println!("Total taches : {}", total);
    println!("à faire : {}", a_faire);
    println!("En cours : {}", en_cours);
    println!("Terminées : {}", terminees);

    let taches_retard = gestionnaire.taches_en_retard();
    println!("\nTaches en retard: {}", taches_retard.len());

    for tache in taches_retard{
        println!("  *   {} (ID: {})", tache.titre, tache.id);
    }

    let projets = gestionnaire.obtenir_tous_projets();
    println!("\nProjet : {}", projets.len());

    for projet in projets{
        let taches_projet = gestionnaire.taches_par_projet(projet.id);
        let terminees_projet = taches_projet.iter()
            .filter(|t| matches!(t.statut, StatutTache::Terminee))
            .count();
        let progression_projet = if taches_projet.is_empty(){
            0.0
        }else{
            (terminees_projet as f64 / taches_projet.len() as f64) * 100.0
        };

        println!("  * {}: {:.1}% ({} taches)", projet.nom, progression_projet, taches_projet.len())

    }

}

fn rechercher_taches(gestionnaire: &GestionnaireTaches){
    println!("\nRecherche de taches");
    println!("1. Par tag");
    println!("2. par priorité");
    println!("3. par projet");
    println!("4. Annuler");

    let choix = lire_input("Vore choix : ");

    match choix.trim(){
        "1" => {
            let tag = lire_input("Tag à rechercher : ");
            if !tag.is_empty(){
                let resultats = gestionnaire.taches_par_tag(&tag);
                afficher_resultat_recherche(resultats, &format!("tag '{}'", tag));
            }
        }

        "2" => {
            println!("Priorité à rechercher : ");
            println!("1. Basse");
            println!("2. Normale");
            println!("3. Haute");
            println!("4. Urgente");

            let choix_priorite = lire_input("Choix (1-4) : ");

            let priorite = match choix_priorite.trim(){
                "1" => Priorite::Basse,
                "2" => Priorite::Normale,
                "3" => Priorite::Haute,
                "4" => Priorite::Urgente,
                _ => {
                    println!("X choix invalide !");
                    return;
                }
            };

            let resultats = gestionnaire.taches_par_priorite(priorite);
            let nom_priorite = match priorite{
                Priorite::Basse => "Basse",
                Priorite::Normale => "Normale",
                Priorite::Haute => "Haute",
                Priorite::Urgente => "Urgente"
            };

            afficher_resultat_recherche(resultats, &format!("priorité '{}'", nom_priorite))
        }

        "3" => {
            let projet_id_str = lire_input("ID du projet : ");
            if let Ok(projet_id) = projet_id_str.parse::<u32>(){
                let resultats = gestionnaire.taches_par_projet(projet_id);
                afficher_resultat_recherche(resultats, &format!("projet ID '{}'", projet_id));
            }else{
                println!("X ID de projet invalide !")
            }
        }

        "4" => println!("X recherche annulée"),

        _ => println!("X choix invlide!")
    }
}

fn afficher_resultat_recherche(taches: Vec<&Tache>, critere: &str){
    println!("\nResultats pour {}: ", critere);

    if taches.is_empty(){
        println!("Aucune tache trouvée");
    }else{
        println!("{} tache(s) trouvée(s)", taches.len());
        for tache in taches{
            afficher_tache_resume(tache);
        }
    }
}

fn truncate(s: &str, max_length: usize) -> String{
    if s.len() <= max_length{
        s.to_string()
    }else{
        format!("{}...", &s[..max_length - 3])
    }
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

