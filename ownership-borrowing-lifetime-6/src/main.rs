struct CacheMulti<'a, 'b, T, U>{
    donnee1: &'a T,
    donnee2: &'b U,
    timestamp: std::time::Instant,
}

impl<'a, 'b, T, U> CacheMulti<'a, 'b, T, U>{
    fn new(donnee1: &'a T, donnee2: &'b U) -> Self{
        CacheMulti{
            donnee1,
            donnee2,
            timestamp: std::time::Instant::now()
        }
    }

    fn get_donnee1(&self) -> &'a T{
        self.donnee1
    }

    fn get_donnee2(&self) -> &'b U{
        self.donnee2
    }
}

fn trouver_plus_long<'a, 'b>(text1: &'a str, text2: &'b str) -> &'a str where 'b: 'a{
    if text1.len() >= text2.len(){
        text1
    }else{
        text2
    }
}


fn main() {
    let texte_long = String::from("ceci est un très long texte");
    let texte_court = "Court";

    let cache = CacheMulti::new(&texte_long, &texte_court);

    println!("Donnée 1 : {}", cache.get_donnee1());
    println!("Donnée 2 : {}", cache.get_donnee2());

    let resultat = trouver_plus_long(&texte_long, &texte_court);
    println!("Plus long : {}", resultat)
}
