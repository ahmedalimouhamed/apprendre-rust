use bibliotheque::Bibliotheque;

#[test]
fn test_integration_complet(){
    let mut bib = Bibliotheque::new();

    let livre_id = bib.ajouter_livre("Test Book".to_string(), "Test Author".to_string(), 2023);
    let membre_id = bib.ajouter_membre("Test user".to_string(), "test@gmail.com".to_string());

    assert!(bib.emprunter_livre(livre_id, membre_id).is_ok());

    let livre = bib.obtenir_livre(livre_id).unwrap();
    assert!(matches!(livre.statut, bibliotheque::StatutLivre::Emprunte));
    assert_eq!(livre.emprunte_par, Some(membre_id));

    let membre = bib.obtenir_membre(membre_id).unwrap();
    assert!(membre.livres_empruntes.contains(&livre_id));

    assert!(bib.retourner_livre(livre_id).is_ok());

    let livre = bib.obtenir_livre(livre_id).unwrap();
    assert!(matches!(livre.statut, bibliotheque::StatutLivre::Disponible));
    assert_eq!(livre.emprunte_par, None);
}

#[test]
fn test_recherche_integration(){
    let mut bib = Bibliotheque::new();

    bib.ajouter_livre("Rust Programming".to_string(), "Author One".to_string(), 2020);
    bib.ajouter_livre("Systems Programming".to_string(), "Author two".to_string(), 2021);
    bib.ajouter_livre("Advanced Rust".to_string(), "Author One".to_string(), 2022);

    let resultats_titre = bib.rechercher_livres_par_titre("rust");
    assert_eq!(resultats_titre.len(), 2);

    let resultats_auteur = bib.rechercher_livres_par_auteur("One");
    assert_eq!(resultats_auteur.len(), 2)
}

#[test]
fn test_integration_erreurs_validation(){
    let mut bib = Bibliotheque::new();

    let livre_id = bib.ajouter_livre("Test Book".to_string(), "Test Author".to_string(), 2020);
    let membre_id = bib.ajouter_membre("Test User".to_string(), "test@gmail.com".to_string());

    assert!(bib.emprunter_livre(999, membre_id).is_err());

    assert!(bib.emprunter_livre(livre_id, 999).is_err());

    assert!(bib.emprunter_livre(livre_id, membre_id).is_ok());

    let autre_membre_id = bib.ajouter_membre("Obtenir User".to_string(), "other@gmail.com".to_string());
    assert!(bib.emprunter_livre(livre_id, autre_membre_id).is_err());

    bib.desactiver_membre(autre_membre_id).unwrap();
    assert!(bib.emprunter_livre(livre_id, autre_membre_id).is_err());

    assert!(bib.retourner_livre(livre_id).is_ok());

    assert!(bib.retourner_livre(livre_id).is_err());

    bib.emprunter_livre(livre_id, membre_id).unwrap();
    assert!(bib.supprimer_livre(livre_id).is_err());
}

#[test]
fn test_integration_statistiques_completes(){
    let mut bib = Bibliotheque::new();

    for i in 1..=10{
        bib.ajouter_livre(
            format!("Book {}", i),
            format!("Author {}", (i % 3) + 1),
            2000 + i as u16
        );
    }

    for i in 1..=5{
        bib.ajouter_membre(
            format!("User {}", i),
            format!("user{}@gmail.com", i)
        );
    }

    bib.emprunter_livre(1, 1).unwrap();
    bib.emprunter_livre(2, 1).unwrap();
    bib.emprunter_livre(3, 2).unwrap();
    bib.emprunter_livre(4, 3).unwrap();

    bib.desactiver_membre(5).unwrap();

    let (total_livres, livres_empruntes, membres_actifs) = bib.statistiques();

    assert_eq!(total_livres, 10);
    assert_eq!(livres_empruntes, 4);
    assert_eq!(membres_actifs, 4);

    let membre1_livres = bib.livres_empruntes_par_membre(1);
    assert_eq!(membre1_livres.len(), 2);

    let membre2_livres = bib.livres_empruntes_par_membre(2);
    assert_eq!(membre2_livres.len(), 1);

    let membre4_livres = bib.livres_empruntes_par_membre(4);
    assert_eq!(membre4_livres.len(), 0);

}

#[test]
fn test_integration_limites_emprunt(){
    let mut bib = Bibliotheque::new();

    for i in 1..=6{
        bib.ajouter_livre(
            format!("Book {}", i), 
            "test Author".to_string(), 
            2020
        );
    }

    let membre_id = bib.ajouter_membre("Test User".to_string(), "test@gmail.com".to_string());

    for i in 1..=5{
        assert!(bib.emprunter_livre(i, membre_id).is_ok(), "Echec de l'emprunt du livre {}", i);
    }

    let membre = bib.obtenir_membre(membre_id).unwrap();
    assert_eq!(membre.livres_empruntes.len(), 5);
    assert!(!membre.peut_emprunter());

    assert!(bib.emprunter_livre(6, membre_id).is_err());
    assert!(bib.retourner_livre(1).is_ok());

    let membre = bib.obtenir_membre(membre_id).unwrap();
    assert_eq!(membre.livres_empruntes.len(), 4);
    assert!(bib.emprunter_livre(6, membre_id).is_ok());
}

