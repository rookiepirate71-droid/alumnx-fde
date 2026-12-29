#[path = "../src/rank.rs"]
mod rank;

fn main() {
    let mut sum = 0u64;
    for i in 0..20_000_000u64 {
        let listed = 1 + i % 17;
        let matched = (i * 29 + 7) % (listed + 1);
        sum += rank::fit(matched, listed, i % 9);
    }
    println!("{sum}");
}
