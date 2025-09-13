fn addition(a: i32, b:i32) -> i32{
    a + b
}

fn main(){
    let resultat = addition(5, 3);
    println!("5 + 3 = {}", resultat);

    let multiplier = |x: i32, y: i32|x * y;
    println!("5 * 3 = {}", multiplier(5, 3));

}