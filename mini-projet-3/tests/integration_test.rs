use mgmt_tasks::{GestionnaireTaches, StatutTache, Priorite};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_cycle_vie_tache_complet(){
    let temp_dir = tempdir().unwrap();
    let mut gestionnaire = creer_gestionnaire_test(&temp_dir);

    let tache_id = gestionnaire.creer_tache("Test tache".to_string());
    assert!(gestionnaire.obtenir_tache(tache_id).is_some());

    gestionnaire.mettre_a_jour_tache(tache_id, |t| {
        t.description = Some("Description test".to_string());
        t.priorite = Priorite::Haute;
    }).unwrap();

    let tache = gestionnaire.obtenir_tache(tache_id).unwrap();
    assert_eq!(tache.description.as_deref(), Some("Description test"));
    assert_eq!(tache.priorite, Priorite::Haute);

    gestionnaire.mettre_a_jour_tache(tache_id, |t|{
        t.avancer_statut()?;
        Ok(())
    }).unwrap();

    let tache = gestionnaire.obtenir_tache(tache_id).unwrap();
    assert_eq!(tache.statut, StatutTache::EnCours);

    let tache_supprimee = gestionnaire.supprimer_tache(tache_id).unwrap();
    assert_eq!(tache_supprimee.titre, "test tache");
    assert!(gestionnaire.obtenir_tache(tache_id).is_none());
}

fn creer_gestionnaire_test(temp_dir: &tempfile::TempDir) -> GestionnaireTaches {
    let data_dir = temp_dir.path().to_str().unwrap();
    let old = std::env::var("DATA_DIR").ok();
    std::env::set_var("DATA_DIR", data_dir);

    let g = GestionnaireTaches::new().unwrap();

    // restaurer à la fin
    if let Some(old_val) = old {
        std::env::set_var("DATA_DIR", old_val);
    } else {
        std::env::remove_var("DATA_DIR");
    }

    g
}
