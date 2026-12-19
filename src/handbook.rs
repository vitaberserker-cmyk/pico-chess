//! Text pages for the built-in handbook screen.
//!
//! Each page has six lines of at most 24 characters, sized for the 4x6 font
//! and the full 128x64 screen. The first pages explain the analog joystick
//! controls; the rest cover pieces, special moves, results and the menus.

pub const PAGE_COUNT: usize = 6;
pub const PAGE_LINES: usize = 6;
pub const MAX_COLUMNS: usize = 24;

pub const PAGE_INDICATORS: [&str; PAGE_COUNT] = ["1/6", "2/6", "3/6", "4/6", "5/6", "6/6"];

pub const PAGES: [[&str; PAGE_LINES]; PAGE_COUNT] = [
    // 1. Moving the cursor and picking up a piece.
    [
        "MOVE THE STICK TO",
        "MOVE THE CURSOR.",
        "PUSH LEFT, RIGHT, UP",
        "OR DOWN ONE SQUARE.",
        "PRESS THE STICK TO",
        "PICK UP A PIECE.",
    ],
    // 2. Moving to a destination, cancelling and leaving.
    [
        "STICK: MOVE CURSOR TO",
        "A DOTTED SQUARE.",
        "PRESS: PLAY THE MOVE.",
        "HOLD: PUT THE PIECE",
        "BACK AND CANCEL.",
        "2S HOLD: BACK TO MENU.",
    ],
    // 3. Special moves.
    [
        "PROMOTION: STICK L/R",
        "PICKS Q R B N, PRESS",
        "PLAYS IT. CASTLE: MOVE",
        "KING TWO SQUARES TO",
        "ROOK. EN PASSANT: TAKE",
        "PAWN THAT JUST JUMPED 2.",
    ],
    // 4. How the pieces move.
    [
        "PAWN: 1 FORWARD, TAKE",
        "DIAGONAL. KNIGHT: L.",
        "BISHOP: DIAGONAL.",
        "ROOK: STRAIGHT.",
        "QUEEN: BOTH.",
        "KING: ONE SQUARE.",
    ],
    // 5. Check, mate and draws.
    [
        "CHECK: SAVE YOUR KING.",
        "CHECKMATE WINS THE GAME.",
        "STALEMATE IS A DRAW.",
        "REPEAT POSITION 3 TIMES",
        "50 QUIET MOVES = DRAW.",
        "2S HOLD RETURNS TO MENU.",
    ],
    // 6. Modes and the hardness choice.
    [
        "MENU: STICK UP/DOWN",
        "PICKS A ROW. PRESS",
        "OPENS THE MODE.",
        "HUMAN VS PC ASKS LEVEL:",
        "EASY / NORMAL / HARD.",
        "PICK LEVEL. PRESS: GO.",
    ],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_fit_the_screen() {
        assert_eq!(PAGES.len(), PAGE_COUNT);
        assert_eq!(PAGE_INDICATORS.len(), PAGE_COUNT);
        for (index, page) in PAGES.iter().enumerate() {
            assert!(page.iter().any(|line| !line.is_empty()), "page {index} is empty");
            for line in page {
                assert!(
                    line.len() <= MAX_COLUMNS,
                    "page {index} line too long ({}): {line:?}",
                    line.len()
                );
                assert!(line.is_ascii());
                assert!(line.bytes().all(|b| (0x20..=0x7E).contains(&b)));
            }
            let indicator = PAGE_INDICATORS[index];
            assert!(indicator.len() <= 5);
            assert!(indicator.starts_with(char::from(b'1' + index as u8)));
            assert!(indicator.ends_with('6'));
        }
    }
}
