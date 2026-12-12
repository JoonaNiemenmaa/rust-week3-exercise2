mod game;

use game::Country::Country;

use std::io;

use crate::game::Player::Player;

fn main() {
    println!("| 1) Finland | 2) Sweden | 3) Norway | 4) Denmark |");
    println!("Choose your country: ");

    let mut syöte = String::new();

    io::stdin()
        .read_line(&mut syöte)
        .expect("Virhe luetessa syötevirtaa");

    let valinta: u32 = syöte.trim().parse().expect("Error parsing choice");

    let player = Player::new(match valinta {
        1 => Country::new(String::from("Finland"), 5_600_000, 900_000, vec![], false),
        2 => Country::new(String::from("Sweden"), 10_000_000, 200_000, vec![], false),
        3 => Country::new(String::from("Norway"), 5_500_000, 100_000, vec![], false),
        4 => Country::new(String::from("Denmark"), 6_000_000, 50_000, vec![], false),
        _ => {
            println!("Unknown choice. Exiting.");
            return;
        }
    });

    println!("| Inspection on your own nation? | y = yes | n = no |");

    syöte.clear();

    io::stdin()
        .read_line(&mut syöte)
        .expect("Virhe luetessa syötevirtaa");

    match syöte.trim() {
        "y" => player.inspect(),
        "n" => println!("The leader is confident. No inspection needed."),
        _ => println!("Unknown choice. Exiting."),
    };
}
