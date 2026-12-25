//! The pixel letters of the game, one text file for each size in `assets/letters`.
//! A letter can be fixed by hand there. Its first line says: the letter, how wide it is
//! with its gap, and where its picture starts, counted from the top of a capital.
use std::sync::LazyLock;

struct Letter {
    wide: i32,
    left: i32,
    top: i32,
    art: Vec<&'static str>,
}

pub(super) struct Letters(Vec<Letter>);

/// All words in the menus and on the HUD.
pub(super) static BODY: LazyLock<Letters> =
    LazyLock::new(|| Letters::read(include_str!("../../../assets/letters/body.txt")));
/// Names: a floor, a boss, a power.
pub(super) static TITLE: LazyLock<Letters> =
    LazyLock::new(|| Letters::read(include_str!("../../../assets/letters/title.txt")));
/// One big word on top of a menu.
pub(super) static HEADLINE: LazyLock<Letters> =
    LazyLock::new(|| Letters::read(include_str!("../../../assets/letters/headline.txt")));

impl Letters {
    /// The file has every sign of a keyboard, from the space to the tilde.
    fn read(file: &'static str) -> Self {
        let letters = file.trim_end().split("\n\n").map(|part| {
            let mut lines = part.lines();
            let mut numbers = lines.next().unwrap_or("").rsplitn(4, ' ');
            let mut number = || numbers.next().and_then(|n| n.parse().ok()).unwrap_or(0);
            let (top, left, wide) = (number(), number(), number());
            Letter {
                wide,
                left,
                top,
                art: lines.collect(),
            }
        });
        Self(letters.collect())
    }

    fn get(&self, letter: char) -> &Letter {
        let place = (letter as usize).checked_sub(' ' as usize);
        place
            .and_then(|at| self.0.get(at))
            .unwrap_or(&self.0['?' as usize - ' ' as usize])
    }

    pub fn width(&self, text: &str) -> i32 {
        text.chars().map(|letter| self.get(letter).wide).sum()
    }

    /// Every letter of a text with its place, `y` being the top of a capital.
    pub fn set<'a>(
        &'a self,
        x: i32,
        y: i32,
        text: &'a str,
    ) -> impl Iterator<Item = (i32, i32, &'a [&'static str])> {
        text.chars().scan(x, move |at, letter| {
            let letter = self.get(letter);
            let from = *at + letter.left;
            *at += letter.wide;
            Some((from, y + letter.top, letter.art.as_slice()))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_has_a_picture_in_every_size() {
        for letters in [&BODY, &TITLE, &HEADLINE] {
            assert_eq!(letters.0.len(), 95);
            assert!(letters.0.iter().all(|letter| letter.wide > 0));
            for (n, letter) in letters.0.iter().enumerate().skip(1) {
                let same = |row: &&str| row.len() == letter.art[0].len();
                assert!(letter.art.iter().all(same), "{n}");
            }
        }
        // The letter that looked like a c.
        assert_eq!(BODY.get('t').art[2], "###");
        assert_eq!(BODY.width("Resume"), 32);
    }
}
