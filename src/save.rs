//! What is kept between launches: the town as it stands and where it was looked at from.
//! A field added after a release has a default, so that the towns players have still load.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::page::Page;
use crate::town::Town;
use crate::view::View;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    pub name: String,
    pub town: Town,
    pub view: View,
    pub rng: Rng,
    pub pace: u8,
    #[serde(default)]
    pub page: Page,
}

/// The name of a town, by its seed.
pub fn name_of(seed: u64) -> String {
    const FIRST: [&str; 24] = [
        "Ash", "Thorn", "Elder", "Wick", "Hart", "Swan", "Oat", "Bracken", "Fen", "Holm", "Lark", "Rook", "Alder",
        "Wether", "Marl", "Goose", "Quill", "Vell", "Honey", "Hazel", "Otter", "Barley", "Linnet", "Candle",
    ];
    const LAST: [&str; 14] = [
        "ford", "bury", "wick", "ham", "ton", "mere", "ley", "stead", "combe", "well", "by", "thorpe", "hurst", "bourne",
    ];
    let mut rng = Rng::new(seed ^ 0x7a_11e5);
    let first = FIRST[rng.index(FIRST.len())];
    loop {
        let last = LAST[rng.index(LAST.len())];
        // Not Wickwick, and no letter three times.
        if !first.to_lowercase().ends_with(&last[..1]) && first.to_lowercase() != last {
            return format!("{first}{last}");
        }
    }
}
