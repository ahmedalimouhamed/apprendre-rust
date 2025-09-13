struct Cache<'a, T>{
    donnee: &'a T,
    timestamp: std::time::Instant,
    duree_vie: std::time::Duration
}

impl<'a, T> Cache<'a, T>{
    fn new(donnee: &'a T, duree_vie: std::time::Duration) -> Self{
        Cache{
            donnee,
            timestamp: std::time::Instant::now(),
            duree_vie
        }
    }

    fn est_valide(&self) -> bool{
        self.timestamp.elapsed() < self.duree_vie
    }

    fn obtenir_donnee(&self) -> Option<&'a T>{
        if self.est_valide(){
            Some(self.donnee)
        }else{
            None
        }
    }
 
}

fn plus_long_texte<'a>(texte1: &'a str, texte2: &'a str) -> &'a str{
    if texte1.len() > texte2.len(){
        texte1
    }else{
        texte2
    }
}

fn main() {
    let important_data = String::from("Donnée très importante");
    let duree_vie = std::time::Duration::from_secs(5);

    let cache = Cache::new(&important_data, duree_vie);

    if let Some(donnee) = cache.obtenir_donnee(){
        println!("Donnée valide : {}", donnee);
    }

    let texte1 = String::from("Court");
    let texte2 = String::from("Beaucoup plues long");

    let plus_long = plus_long_texte(&texte1, &texte2);
    println!("Le plus long : {}", plus_long);

    std::thread::sleep(std::time::Duration::from_secs(6));

    match cache.obtenir_donnee(){
        Some(d) => println!("Toujours valide : {}", d),
        None => println!("Cache expiré")
    }
}
