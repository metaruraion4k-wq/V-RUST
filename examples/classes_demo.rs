// V-RUST IDE - Simple Console Version
// (C) 2026 SVILUPPATO DA: Andrea De Villa, TUTTI I DIRITTI RISERVATI.
//

#![allow(warnings)]
struct Giocatore {
    pub nome: String,
    pub punteggio: i32,
}

impl Giocatore {
    pub fn new(nome_giocatore: String) -> Giocatore {
        let mut g: Giocatore = Giocatore {
            nome: nome_giocatore,
            punteggio: 0,
        };
        return g;
    }
    pub fn aggiungi_punti(&mut self, punti: i32) -> () {
        self.punteggio = (self.punteggio + punti);
    }
}

fn main() -> () {
    let mut g1: Giocatore = Giocatore::new(String::from("Eroe"));
    g1.aggiungi_punti(100);
    if (g1.punteggio > 50) {
        println!("{}", String::from("Ottimo punteggio!"));
    } else {
        println!("{}", String::from("Devi migliorare!"));
    }
    let mut i: i32 = 0;
    while (i < 3) {
        println!("{}", String::from("Ciclo while!"));
        i = (i + 1);
    }
}
