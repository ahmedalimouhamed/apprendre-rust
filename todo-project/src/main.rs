use std::collections::HashMap;

struct GestionnaireTaches{
    taches: HashMap<u32, String>,
    prochain_id: u32,
}

impl GestionnaireTaches{
    fn new() -> Self{
        GestionnaireTaches { 
            taches: HashMap::new(), 
            prochain_id: 1, 
        }
    }

    fn ajouter_tache(&mut self, description: String)->u32{
        let id = self.prochain_id;
        self.taches.insert(id, description);
        self.prochain_id += 1;
        id
    }

    fn supprimer_tache(&mut self, id:u32) -> Option<String>{
        self.taches.remove(&id)
    }

    fn lister_taches(&self){
        if self.taches.is_empty(){
            println!("Aucune tâche !");
        }else{
            for(id, desc) in &self.taches{
                println!("{} : {}", id, desc);
            }
        }
    }
}

fn main() {
    let mut gestionnaire = GestionnaireTaches::new();

    let id1 = gestionnaire.ajouter_tache(String::from("Apprendre Rust"));
    let id2 = gestionnaire.ajouter_tache(String::from("Faire du sport"));

    gestionnaire.lister_taches();

    gestionnaire.supprimer_tache(id1);
    println!("\nAprès suppression : ");
    gestionnaire.lister_taches();
}
