const FNV_OFFSET: u32 = 2_166_136_261;
const FNV_PRIME: u32 = 16_777_619;
const UINT32: f64 = 4_294_967_296.0;

fn stir(value: u32, text: &str) -> u32 {
    text.chars().fold(value, |value, char| (value ^ char as u32).wrapping_mul(FNV_PRIME))
}

fn finish(mut value: u32) -> u32 {
    value = (value ^ (value >> 16)).wrapping_mul(0x85eb_ca6b);
    value = (value ^ (value >> 13)).wrapping_mul(0xc2b2_ae35);

    value ^ (value >> 16)
}

pub(crate) fn hash(text: &str) -> u32 {
    finish(stir(FNV_OFFSET, text))
}

fn unit_of(seed: &str, key: &[&str]) -> f64 {
    let keyed = key.iter().fold(FNV_OFFSET, |value, part| stir(value, part));

    f64::from(finish(stir(stir(keyed, "\0"), seed))) / UINT32
}

pub(crate) fn unit(seed: &str, key: &str) -> f64 {
    unit_of(seed, &[key])
}

/// Picks one of the options, as often as its weight says.
pub(crate) fn pick<T: Copy>(seed: &str, key: &str, options: &[(T, &str, f64)]) -> T {
    let mut winner = options[0].0;
    let mut best = -1.0;

    for (option, name, weight) in options {
        let score = unit_of(seed, &[key, ":", name]).powf(1.0 / weight);

        if score > best {
            best = score;
            winner = *option;
        }
    }

    winner
}

const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";

/// A number in as few letters and digits as they allow.
pub(crate) fn base36(mut value: u32) -> String {
    let mut digits = Vec::with_capacity(7);

    loop {
        digits.push(DIGITS[(value % 36) as usize]);
        value /= 36;

        if value == 0 {
            break;
        }
    }

    digits.iter().rev().map(|digit| char::from(*digit)).collect()
}
