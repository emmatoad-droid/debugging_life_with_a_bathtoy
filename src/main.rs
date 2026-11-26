use std::time::{SystemTime, UNIX_EPOCH};

const QUACKS: [&str; 5] = ["Quack.", "QUACK.", "Quack?", "...quack.", "Quack quack."];

const WISDOM: [&str; 10] = [
    "You don't have to solve it today. Explain it to someone first. Preferably me.",
    "It's probably a semicolon. It's always a semicolon.",
    "Rest isn't a bug. Stop trying to fix it.",
    "Three hours of staring? The problem isn't the code. It's the staring.",
    "Say it out loud. The answer is hiding in the explaining.",
    "The borrow checker isn't against you, love. It's just very worried about you.",
    "Not every error is a verdict. Some are just the compiler being thorough.",
    "Drink some water. Then try again.",
    "Nobody knows what they're doing. Some of us just have a duck.",
    "Texts you shouldn't send? Don't send them. Tell me instead.",
];

// Tiny hash so the picks feel random without needing the rand crate
fn mix(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    x
}

fn main() {
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;

    let quack = QUACKS[(mix(seed) % QUACKS.len() as u64) as usize];
    let wisdom = WISDOM[(mix(seed ^ 0x9e3779b97f4a7c15) % WISDOM.len() as u64) as usize];

    println!(
        r#"
    __
___( o)>   {quack}
\ <_. )
 `---'
"#
    );
    println!("🦆 {wisdom}\n");
}
