use std::collections::HashMap;

use crate::state::spin_sign::SpinSign;

pub fn calculate_outcome(bet: u64, middle: [SpinSign; 5]) -> u64 {
    let mut multiplier: u64 = 0;

    let mut counts: HashMap<SpinSign, u64> = HashMap::new();
    middle
        .iter()
        .for_each(|sign| *counts.entry(sign.clone()).or_insert(0) += 1);

    counts
        .into_iter()
        .for_each(|(sign, amount)| multiplier += sign.multiplier(amount.try_into().unwrap()));

    bet * multiplier
}

pub fn number_to_sign(num: u16) -> SpinSign {
    match num {
        0..=359 => SpinSign::Bull,
        360..=659 => SpinSign::Diamond,
        660..=1259 => SpinSign::Bar,
        1260..=1978 => SpinSign::Candle,
        1979..=2936 => SpinSign::Ring,
        2937..=4373 => SpinSign::GreenSquare,
        4374..=5811 => SpinSign::BlueSquare,
        5812..=7489 => SpinSign::Plus,
        7850..=9167 => SpinSign::Candle,
        9168..=9767 => SpinSign::Wild,
        _ => SpinSign::Scatter,
    }
}
