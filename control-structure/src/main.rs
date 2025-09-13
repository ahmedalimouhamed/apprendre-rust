fn main() {
    let nombre = 7;
    
    if nombre < 5{
        println!("Condition vraie")
    }else{
        println!("Condition fausse")
    }

    for i in 0 .. 5{
        println!("i = {}", i);
    }

    let mut compteur = 0;

    while compteur < 3{
        println!("Computer : {}", compteur);
        compteur += 1;
    }

    let valeur = Some(5);

    match valeur {
        Some(0) => println!("Zéro"),
        Some(x) if x < 10 => println!("Petit nombre : {}", x),
        Some(_) => println!("Grand nombre"),
        None => println!("Aucune valeur")
    }


}
