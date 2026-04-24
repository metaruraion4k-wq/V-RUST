// V-RUST Calculator Example
// (C) 2026 SVILUPPATO DA: Andrea De Villa, TUTTI I DIRITTI RISERVATI.
//

#![allow(warnings)]
fn main() -> () {
    println!("{}", String::from("--- CALCOLATRICE V-RUST ---"));
    let mut a: i32 = 15;
    let mut b: i32 = 5;
    println!("{}", String::from("Numeri scelti: 15 e 5"));
    let mut somma: i32 = (a + b);
    let mut differenza: i32 = (a - b);
    let mut prodotto: i32 = (a * b);
    let mut quoziente: i32 = (a / b);
    if (somma > 10) {
        println!("{}", String::from("La somma è maggiore di 10!"));
    }
    println!("{}", String::from("Calcoli completati."));
}
