use rand::seq::SliceRandom;
use rand::thread_rng;
use std::io;

#[derive(Clone, Copy)]
struct Card {
    rank: &'static str,
    suit: &'static str,
    value: u8,
}

fn create_deck() -> Vec<Card> {
    let suits = ["♠", "♥", "♦", "♣"];
    let ranks = [
        ("A", 11), ("2", 2), ("3", 3), ("4", 4), ("5", 5), ("6", 6),
        ("7", 7), ("8", 8), ("9", 9), ("10", 10), ("J", 10), ("Q", 10), ("K", 10),
    ];

    let mut deck = Vec::new();
    for suit in suits.iter() {
        for (rank, value) in ranks.iter() {
            deck.push(Card {
                rank,
                suit,
                value: *value,
            });
        }
    }
    deck
}

fn draw_card(deck: &mut Vec<Card>) -> Card {
    deck.pop().expect("¡Se acabó el mazo!")
}

fn calculate_score(hand: &Vec<Card>) -> u8 {
    let mut total: u8 = hand.iter().map(|c| c.value).sum();
    let mut aces = hand.iter().filter(|c| c.rank == "A").count();

    while total > 21 && aces > 0 {
        total -= 10;
        aces -= 1;
    }
    total
}

fn render_card(card: &Card) -> Vec<String> {
    vec![
        "┌─────────┐".to_string(),
        format!("│{:<2}       │", card.rank),
        "│         │".to_string(),
        format!("│    {}    │", card.suit),
        "│         │".to_string(),
        format!("│       {:>2}│", card.rank),
        "└─────────┘".to_string(),
    ]
}

fn render_hands_side_by_side(player: &Vec<Card>, dealer: &Vec<Card>, hide_dealer: bool) {
    let player_cards: Vec<Vec<String>> = player.iter().map(render_card).collect();
    let dealer_cards: Vec<Vec<String>> = dealer
        .iter()
        .enumerate()
        .map(|(i, card)| {
            if hide_dealer && i == 1 {
                vec![
                    "┌─────────┐".to_string(),
                    "│░░░░░░░░░│".to_string(),
                    "│░░░░░░░░░│".to_string(),
                    "│░░░░░░░░░│".to_string(),
                    "│░░░░░░░░░│".to_string(),
                    "│░░░░░░░░░│".to_string(),
                    "└─────────┘".to_string(),
                ]
            } else {
                render_card(card)
            }
        })
        .collect();

    println!("\nDEALER{}PLAYER", " ".repeat(25));
    for i in 0..7 {
        for card in &dealer_cards { print!("{} ", card[i]); }
        print!("    "); 
        for card in &player_cards { print!("{} ", card[i]); }
        println!();
    }
}

fn main() {
    println!("=== BIENVENIDO A BLACKJACK RUST ===");
    println!("(Presiona Ctrl+C para salir en cualquier momento)\n");

    // Bucle principal del juego (Nueva partida)
    loop {
        let mut deck = create_deck();
        deck.shuffle(&mut thread_rng());

        let mut player_hand = vec![draw_card(&mut deck), draw_card(&mut deck)];
        let mut dealer_hand = vec![draw_card(&mut deck), draw_card(&mut deck)];

        // Turno del jugador
        loop {
            render_hands_side_by_side(&player_hand, &dealer_hand, true);
            let player_score = calculate_score(&player_hand);
            println!("Tu total: {}", player_score);

            if player_score > 21 {
                println!("💥 Te pasaste de 21. El Dealer gana.");
                break; // Sale al cálculo de resultados
            }

            println!("¿Pedir carta? (s/n)");
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();

            if input.trim().to_lowercase() == "s" {
                player_hand.push(draw_card(&mut deck));
            } else {
                break;
            }
        }

        let player_score = calculate_score(&player_hand);

        // Turno del Dealer (solo si el jugador no se pasó)
        if player_score <= 21 {
            println!("\nTurno del dealer...");
            while calculate_score(&dealer_hand) < 17 {
                dealer_hand.push(draw_card(&mut deck));
            }
        }

        // Mostrar resultado final de la mano
        render_hands_side_by_side(&player_hand, &dealer_hand, false);
        let dealer_score = calculate_score(&dealer_hand);

        println!("\n--- RESULTADOS ---");
        println!("Jugador: {} | Dealer: {}", player_score, dealer_score);

        if player_score > 21 {
            println!("😢 Perdiste esta ronda.");
        } else if dealer_score > 21 {
            println!("🎉 ¡El Dealer se pasó! Ganaste.");
        } else if player_score > dealer_score {
            println!("🎉 ¡Ganaste!");
        } else if player_score < dealer_score {
            println!("😢 Perdiste.");
        } else {
            println!("🤝 Empate.");
        }

        println!("\n_________________________________________________\n");
        println!("Iniciando nueva partida...");
    }
}