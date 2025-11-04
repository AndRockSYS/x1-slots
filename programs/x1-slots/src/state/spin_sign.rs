#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpinSign {
    Bull,
    Diamond,
    Bar,
    Candle,
    Ring,
    GreenSquare,
    BlueSquare,
    Plus,
    Circle,
    Wild,
    Scatter,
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
        7850..=9167 => SpinSign::Circle,
        9168..=9767 => SpinSign::Wild,
        _ => SpinSign::Scatter,
    }
}

impl SpinSign {
    pub fn multiplier(self, amount: usize) -> u64 {
        let bull = [0, 30, 76, 202, 300];
        let diamond = [0, 13, 30, 121, 152];
        let bar = [0, 6, 17, 86, 121];
        let candle = [0, 3, 12, 61, 101];
        let ring = [0, 2, 6, 20, 81];
        let green_square = [0, 1, 2, 10, 30];
        let blue_square = [0, 1, 2, 10, 30];
        let plus = [0, 1, 2, 5, 20];
        let circle = [0, 1, 2, 10, 20];
        let scatter = [0, 0, 15, 40, 80];

        match self {
            SpinSign::Bull => bull[amount - 1],
            SpinSign::Diamond => diamond[amount - 1],
            SpinSign::Bar => bar[amount - 1],
            SpinSign::Candle => candle[amount - 1],
            SpinSign::Ring => ring[amount - 1],
            SpinSign::GreenSquare => green_square[amount - 1],
            SpinSign::BlueSquare => blue_square[amount - 1],
            SpinSign::Plus => plus[amount - 1],
            SpinSign::Circle => circle[amount - 1],
            SpinSign::Scatter => scatter[amount - 1],
            _ => 1,
        }
    }
}
