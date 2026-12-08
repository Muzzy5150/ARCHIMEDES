//! Small educational models. Real public-key operations live in the cryptography adapter.
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
pub fn demonstrate(key: char, text: &str, seed: u64) -> String {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    match key {
        '6' => {
            let shift = 1 + seed % 25;
            let cipher = text
                .chars()
                .map(|c| {
                    if c.is_ascii_alphabetic() {
                        let base = if c.is_ascii_lowercase() { b'a' } else { b'A' };
                        char::from(base + ((c as u8 - base) + shift as u8) % 26)
                    } else {
                        c
                    }
                })
                .collect::<String>();
            format!(
                "Caesar substitution   /   shift {shift}\n{cipher}\n\nOnly 26 shifts exist. Repeated letters retain their pattern."
            )
        }
        '7' => {
            let bit = usize::from(rng.r#gen::<bool>());
            let error = rng.gen_range(0..3);
            let mut word = [bit; 3];
            word[error] ^= 1;
            format!(
                "Repetition code   /   one simulated bit flip\nEncoded {bit}{bit}{bit}  →  received {}{}{}\nMajority decoder returns {}. Two flips exceed its correction radius.",
                word[0],
                word[1],
                word[2],
                usize::from(word.iter().sum::<usize>() >= 2)
            )
        }
        '8' => {
            let (mut kept, mut errors) = (0, 0);
            for _ in 0..256 {
                let a = rng.r#gen::<bool>();
                let b = rng.r#gen::<bool>();
                let bit = rng.r#gen::<bool>();
                let measured = if a == b { bit } else { rng.r#gen() };
                if a == b {
                    kept += 1;
                    errors += usize::from(measured != bit)
                }
            }
            format!(
                "BB84 basis sifting   /   LOCAL SIMULATION\n256 ideal preparations · {kept} matching bases · {errors} sifted errors\nNo channel noise or adversary. This illustrates basis choice only."
            )
        }
        _ => {
            let point = (rng.gen_range(-4..=4), rng.gen_range(-4..=4));
            let e = rng.gen_range(-1..=1);
            let y = 3 * point.0 + 5 * point.1 + e;
            format!(
                "Noisy linear sample   /   teaching example over Z₁₇\na=(3,5)   s=({},{})   error={e}\nb=⟨a,s⟩+e mod 17 = {}\nSmall error obscures the exact modular equation. ML-KEM uses structured polynomial modules and much larger parameters.",
                point.0,
                point.1,
                ((y % 17) + 17) % 17
            )
        }
    }
}
