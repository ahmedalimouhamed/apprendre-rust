fn main() {
    /* 
    let x:i32 = 5;
    print!("La valeur de x est {}", x);

    let mut y:i32 = 0;
    println!("La valeur précédent de y est {}", y);
    y = 15;
    println!("La derniere valeur de y est {}", y);

    const MAX_POINTS: u32 = 100_000;
    println!("Maximum de points : {}", MAX_POINTS)
    */

    let entier: i32 = 45;
    let flottant: f64 = 3.14;
    let boolean: bool = true;
    let character: char = 'a';

    print!("Entier : {}\nFlottant : {}\nboolean : {}\nCharacter : {}", entier, flottant, boolean, character);

    let tuple: (i32, f64, char) = (500, 6.4, 'z');
    let (a, b, c) = tuple;

    println!("A : {}, B : {}, C : {}", a, b, c);

    let array = [1,2,3,4,5];
    let premier = array[0];

    println!("\nPremier : {}", premier);

    for test in array   {
        println!("{}", test);
    }

}
