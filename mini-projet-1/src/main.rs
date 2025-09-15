#[derive(Debug, Clone)]

struct Utilisateur{
    id: u32,
    nom: String,
    email: String,
    age: u8
}

struct GestionnaireUtilisateurs{
    utilisateurs : Vec<Utilisateur>,
    prochain_id: u32
}

impl GestionnaireUtilisateurs {
    fn new() -> Self{
        GestionnaireUtilisateurs { 
            utilisateurs: Vec::new(), 
            prochain_id: 1 
        }
    }

    fn ajouter_utilisateur(&mut self, nom: String, email: String, age: u8) -> &Utilisateur{
        let utilisateur = Utilisateur{
            id: self.prochain_id,
            nom,
            email,
            age
        };

        self.utilisateurs.push(utilisateur);
        self.prochain_id += 1;

        self.utilisateurs.last().unwrap()
    }

    fn obtenir_tous_utilisateurs(&self) -> &[Utilisateur]{
        &self.utilisateurs
    }

    fn trouver_utilisateur_par_id(&self, id:u32) -> Option<&Utilisateur>{
        self.utilisateurs.iter().find(|u| u.id == id)
    }

    fn mettre_a_jour_utilisateur(
        &mut self,
        id: u32,
        nom: Option<String>,
        email: Option<String>,
        age: Option<u8>
    ) -> Result<&Utilisateur, String>{
        if let Some(utilisateur) = self.utilisateurs.iter_mut().find(|u| u.id == id){
            if let Some(nom) = nom{
                utilisateur.nom = nom;
            }

            if let Some(email) = email{
                utilisateur.email = email;
            }

            if let Some(age) = age{
                utilisateur.age = age;
            }

            Ok(utilisateur)
        }else{
            Err(format!("Utilisateur avec ID {} non trouvé", id))
        }
    }

    fn supprimer_utilisateur(&mut self, id:u32) -> Result<Utilisateur, String>{
        if let Some(pos) = self.utilisateurs.iter().position(|u| u.id == id){
            Ok(self.utilisateurs.remove(pos))
        }else{
            Err(format!("Utilisateur avec ID {} non trouvé", id))
        }
    }

    fn rechercher_par_nom(&self, nom: &str) -> Vec<&Utilisateur>{
        self.utilisateurs.iter()
            .filter(|u| u.nom.to_lowercase().contains(&nom.to_ascii_lowercase()))
            .collect()
    }

    fn filter_par_age(&self, age_min: u8, age_max:u8) -> Vec<&Utilisateur>{
        self.utilisateurs.iter()
            .filter(|u| u.age >= age_min && u.age <= age_max)
            .collect()
    }

    fn nombre_utilisateurs(&self) -> usize{
        self.utilisateurs.len()
    }

    fn email_existe(&self, email: &str) -> bool{
        self.utilisateurs.iter().any(|u| u.email == email)
    }
}

use std::io;

fn afficher_menu(){
    println!("\n=== Gestionnaire d'utilisateurs ===");
    println!("1. Ajouter un utilisateur");
    println!("2. Lister tous les utilisateurs");
    println!("3. Trouver un utilisateur par ID");
    println!("4. Mettre à jour un utilisateur");
    println!("5. Supprimer un utilisateur");
    println!("6. Rechercher par nom");
    println!("7. Filter par age");
    println!("8. Statistiqued");
    println!("9. Quitter");
    println!("======================================");
    print!("Votre choix : ")
}

fn lire_input(prompt: &str) -> String{
    print!("{}", prompt);
    io::Write::flush(&mut io::stdout()).unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn main() {
    let mut gestionnaire = GestionnaireUtilisateurs::new();

    gestionnaire.ajouter_utilisateur(
        "Alice Dupont".to_string(),
        "alice@gmail.com".to_string(),
        25
    );

    gestionnaire.ajouter_utilisateur(
        "Bob Marlin".to_string(),
        "bob@gmail.com".to_string(),
        30
    );

    loop{
        afficher_menu();
        let mut choix = String::new();
        io::stdin().read_line(&mut choix).unwrap();

        match choix.trim(){
            "1" => ajouter_utilisateur(&mut gestionnaire),
            "2" => lister_utilisateurs(&gestionnaire),
            "3" => trouver_utilisateur_par_id(&gestionnaire),
            "4" => mettre_a_jour_utilisateur(&mut gestionnaire),
            "5" => supprimer_utilisateur(&mut gestionnaire),
            "6" => rechercher_par_nom(&gestionnaire),
            "7" => filtrer_par_age(&gestionnaire),
            "8" => afficher_statistiques(&gestionnaire),
            "9" => {
                println!("Au revoir ! ");
                break;
            } 
            _ => println!("Choix  invalide !")
        }
    }
}

fn ajouter_utilisateur(gestionnaire: &mut GestionnaireUtilisateurs){
    println!("\n--- Ajouter Un Utilisateur ---");

    let nom = lire_input("Nom : ");
    let email = lire_input("Email : ");
    let age_str = lire_input("Age : ");

    let age: u8 = match age_str.parse(){
        Ok(age) => age,
        Err(_) => {
            println!("Age invalide !");
            return;
        }
    };

    if gestionnaire.email_existe(&email){
        println!("Erreur : Cet email existe déja !");
        return;
    }

    let utilisateur = gestionnaire.ajouter_utilisateur(nom, email, age);
    println!("utilisateur ajouté : {:?}", utilisateur);
}

fn lister_utilisateurs(gestionnaire: &GestionnaireUtilisateurs){
    println!("\n--- Liste des Utilisateurs ---");

    let utilisateurs = gestionnaire.obtenir_tous_utilisateurs();

    if utilisateurs.is_empty(){
        println!("Aucun utilisateur trouvé.")
    }else{
        for utilisateur in utilisateurs{
            println!("ID  {} | nom : {} | Email : {} | Age : {}", utilisateur.id, utilisateur.nom, utilisateur.email, utilisateur.age);
        }
    }
}

fn trouver_utilisateur_par_id(gestionnaire: &GestionnaireUtilisateurs){
    println!("\n--- Trouver Utilisateur par ID ---");

    let id_str = lire_input("ID de l'utilisateur : ");

    let id: u32 = match id_str.parse(){
        Ok(id) => id,
        Err(_) => {
            println!("ID invalide !");
            return;
        }
    };

    match gestionnaire.trouver_utilisateur_par_id(id){
        Some(utilisateur) => {
            println!("Utilisateur trouvé : {:?}", utilisateur);
        }

        None => {
            println!(" Aucun utilisateur trouvé avec l'ID {}", id);
        }
    }

}

fn mettre_a_jour_utilisateur(gestionnaire: &mut GestionnaireUtilisateurs) {
    println!("\n--- Mettre a jour un utilisateur ---");

    let id_str = lire_input("ID de l'utilisateur à modifier : ");
    let id: u32 = match id_str.parse() {
        Ok(id) => id,
        Err(_) => {
            println!("ID invalide !");
            return;
        }
    };

    let nom = lire_input("Nouveau nom (laisser vide pour ne pas changer) : ");
    let email = lire_input("Nouvel email (laisser vide pour ne pas changer) : ");
    let age_str = lire_input("Nouvel age (laisser vide pour ne pas changer) : ");

    let nom_option = if nom.is_empty() { None } else { Some(nom) };
    let email_option = if email.is_empty() { None } else { Some(email) };
    let age_option = if age_str.is_empty() {
        None
    } else {
        match age_str.parse() {
            Ok(age) => Some(age),
            Err(_) => {
                println!("Age invalide !");
                return;
            }
        }
    };

    match gestionnaire.mettre_a_jour_utilisateur(id, nom_option, email_option, age_option) {
        Ok(utilisateur) => println!("Utilisateur mis à jour : {:?}", utilisateur),
        Err(err) => println!("Erreur : {}", err),
    }
}


fn supprimer_utilisateur(gestionnaire: &mut GestionnaireUtilisateurs){
    println!("\n--- Supprimer un utilisateur ---");

    let id_str = lire_input("ID de l'utilisateur à supprimer : ");
    let id: u32 = match id_str.parse(){
        Ok(id) => id,
        Err(_) => {
            println!("ID invalide !");
            return;
        }
    };

    match gestionnaire.supprimer_utilisateur(id){
        Ok(utilisateur) => {
            println!("utilisateur supprimé : {:?}", utilisateur);
        }

        Err(err) => {
            println!("Erreur : {}", err);
        }
    }
}

fn rechercher_par_nom(gestionnaire: & GestionnaireUtilisateurs){
    println!("\n--- Rechercher par nom ---");

    let nom = lire_input("Nom à rechercher : ");
    let resultats = gestionnaire.rechercher_par_nom(&nom);

    if resultats.is_empty(){
        println!("Aucun utilisateur trouvé avec '{}'", nom);
    }else{
        println!("Résultat de la recherche : ");

        for utilisateur in resultats{
            println!("ID : {} | Nom : {} | Email : {} Age : {}", utilisateur.id, utilisateur.nom, utilisateur.email, utilisateur.age);
        }
    }
}

fn filtrer_par_age(gestionnaire: & GestionnaireUtilisateurs){
    println!("\n--- Filtrer par age ---");

    let age_min_str = lire_input("Age minimum : ");
    let age_max_str = lire_input("Age maximum : ");

    let age_min: u8 = match age_min_str.parse(){
        Ok(age) => age,
        Err(_) => {
            println!("Age minimum invalide");
            return;
        }
    };

    let age_max: u8 = match age_max_str.parse(){
        Ok(age) => age,
        Err(_) => {
            println!("Age maximum invalide !");
            return;
        }
    };

    let resultats = gestionnaire.filter_par_age(age_min, age_max);

    if resultats.is_empty(){
        println!("Aucun utilisateur trouvé entre {} et {} ans", age_min, age_max);
    }else{
        println!("Utilisateurs entre {} et {}", age_min, age_max);

        for utilisateur in resultats{
            println!("ID : {} | Nom : {} | Email : {} | Age : {}", utilisateur.id, utilisateur.nom, utilisateur.email, utilisateur.age);
        }
    }
}


fn afficher_statistiques(gestionnaire: &GestionnaireUtilisateurs){
    println!("\n--- statistiques ---");
    println!("Nombre total d'utilisateurs : {}", gestionnaire.nombre_utilisateurs());

    if gestionnaire.nombre_utilisateurs() > 0{
        let ages : Vec<u8> = gestionnaire.obtenir_tous_utilisateurs()
            .iter()
            .map(|u| u.age)
            .collect();

        let age_moyen: f32 = ages.iter().map(|&a| a as f32).sum::<f32>() / ages.len() as f32;
        let age_min = ages.iter().min().unwrap();
        let age_max = ages.iter().max().unwrap();

        println!("Age moyen : {:.1} ans", age_moyen);
        println!("Age minimum: {} ans", age_min);
        println!("Age Maximum: {} ans",age_max );
    }
}

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn test_ajouter_utilisateur(){
        let mut gestionnaire = GestionnaireUtilisateurs::new();
        let utilisateur = gestionnaire.ajouter_utilisateur(
            "test".to_string(), 
            "test@gmail.com".to_string(),
            25
        );

        assert_eq!(utilisateur.nom, "test");
        assert_eq!(gestionnaire.nombre_utilisateurs(), 1);
    }

    #[test]
    fn test_trouver_utilisateur(){
        let mut gestionnaire = GestionnaireUtilisateurs::new();
        gestionnaire.ajouter_utilisateur(
            "Test".to_string(),
            "test@gmail.com".to_string(),
            25
        );

        assert!(gestionnaire.trouver_utilisateur_par_id(1).is_some());
        assert!(gestionnaire.trouver_utilisateur_par_id(999).is_none());
    }

    #[test]
    fn test_mettre_a_jour_utilisateur(){
        let mut gestionnaire = GestionnaireUtilisateurs::new();
        gestionnaire.ajouter_utilisateur(
            "Test".to_string(),
            "test@gmail.com".to_string(),
            25
        );

        let result = gestionnaire.mettre_a_jour_utilisateur(
            1, 
            Some("Nouveau nom".to_string()), 
            None, 
            Some(30)
        );

        assert!(result.is_ok());
        let utilisateur = result.unwrap();
        assert_eq!(utilisateur.nom, "Nouveau nom");
        assert_eq!(utilisateur.age, 30);
    }

    #[test]
    fn test_supprimer_utilisateur(){
        let mut gestionnaire = GestionnaireUtilisateurs::new();
        gestionnaire.ajouter_utilisateur(
            "Test".to_string(),
            "test@gmail.com".to_string(),
            25
        );

        let result = gestionnaire.supprimer_utilisateur(1);
        assert!(result.is_ok());
        assert_eq!(gestionnaire.nombre_utilisateurs(), 0);
    }

    #[test]
    fn test_email_existe(){
        let mut gestionnaire = GestionnaireUtilisateurs::new();
        gestionnaire.ajouter_utilisateur(
            "Test".to_string(),
            "test@gmail.com".to_string(),
            25
        );

        assert!(gestionnaire.email_existe("test@gmail.com"));
        assert!(!gestionnaire.email_existe("abc@gmail.com"));
    }
}