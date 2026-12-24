//! Which name belongs to what. The names themselves are in `lang/`, one file
//! for each language, and `lang.rs` reads them.

use crate::panchang::Kala;

/// Its place in the list `tithis`: the first fourteen are the same in both
/// halves of the month, then come Purnima and Amavasya.
pub fn tithi(index: u32) -> usize {
    match index {
        29 => 15,
        n => n as usize % 15,
    }
}

/// Its place in the list `karanas`: the seven that take turns, then the four
/// that come once a month.
pub fn karana(index: u32) -> usize {
    match index {
        0 => 10,
        n @ 1..=56 => (n as usize - 1) % 7,
        n => n as usize - 50,
    }
}

/// A festival kept by a tithi of a lunar month.
#[derive(PartialEq, Debug)]
pub struct Festival {
    /// The amanta month, 0 is Chaitra.
    pub month: u32,
    /// 0 to 14 in the bright half, 15 to 29 in the dark one.
    pub tithi: u32,
    pub kala: Kala,
}

const fn on(month: u32, tithi: u32, kala: Kala) -> Festival {
    Festival { month, tithi, kala }
}

/// In the order of the list `festivals` in `lang/`.
pub const FESTIVALS: &[Festival] = {
    use Kala::*;
    &[
        on(0, 0, Sunrise),       // Ugadi, Gudi Padwa
        on(0, 8, Midday),        // Ram Navami
        on(0, 14, Sunrise),      // Hanuman Jayanti
        on(1, 2, Morning),       // Akshaya Tritiya
        on(1, 14, Sunrise),      // Buddha Purnima
        on(3, 1, Sunrise),       // Rath Yatra
        on(3, 14, Sunrise),      // Guru Purnima
        on(4, 4, Sunrise),       // Nag Panchami
        on(4, 14, Sunrise),      // Raksha Bandhan
        on(4, 22, Janmashtami),  // Krishna Janmashtami
        on(5, 2, Sunrise),       // Hartalika Teej
        on(5, 3, Midday),        // Ganesh Chaturthi
        on(5, 13, Sunrise),      // Anant Chaturdashi
        on(5, 29, Afternoon),    // Sarva Pitru Amavasya
        on(6, 0, Sunrise),       // Navaratri begins
        on(6, 7, Sunrise),       // Durga Ashtami
        on(6, 9, Afternoon),     // Dussehra
        on(6, 14, Midnight),     // Sharad Purnima
        on(6, 18, Moonrise),     // Karwa Chauth
        on(6, 27, Dusk),         // Dhanteras
        on(6, 29, Dusk),         // Diwali
        on(7, 0, Sunrise),       // Govardhan Puja
        on(7, 1, Midday),        // Bhai Dooj
        on(7, 5, Sunrise),       // Chhath Puja
        on(7, 14, Sunrise),      // Kartika Purnima
        on(10, 4, Midday),       // Vasant Panchami
        on(10, 28, Midnight),    // Maha Shivaratri
        on(11, 14, Holika),      // Holika Dahan
    ]
};
