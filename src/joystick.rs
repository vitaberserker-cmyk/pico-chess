//! Analog joystick decoding for the chess cursor.
//!
//! The stick has two potentiometer axes read by the RP2350 ADC (12-bit,
//! 0..=4095) and a press button on a normal GPIO with a pull-up. This module
//! turns the noisy axis samples into one `Direction` per push. The stick must
//! come back near the centre before it can fire again, so a held stick moves
//! the cursor by exactly one square.
//!
//! Default wiring: ADC low means left/up, ADC high means right/down. If your
//! module works the other way, set the invert flags in `main.rs`.

/// A stick push. Coordinates are in chess terms: `Up` increases the rank
/// (towards Black on screen), `Down` decreases it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// ADC value at the electrical centre of a 12-bit reading.
pub const ADC_CENTER: u16 = 2048;
/// Tilt threshold: about 18% away from the centre (750 counts).
pub const TILT_THRESHOLD: i32 = 750;
/// Release threshold: the stick must come within about 9% of the centre
/// (350 counts) before another push can fire.
pub const RELEASE_THRESHOLD: i32 = 350;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct JoystickDecoder {
    active: Option<Direction>,
    invert_x: bool,
    invert_y: bool,
}

impl JoystickDecoder {
    pub const fn new(invert_x: bool, invert_y: bool) -> Self {
        Self {
            active: None,
            invert_x,
            invert_y,
        }
    }

    /// True while a push is still held and the stick has not returned to the
    /// centre.
    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// Feeds one pair of ADC samples. Returns `Some(direction)` on the first
    /// sample of a new push, then `None` until the stick returns to centre.
    pub fn update(&mut self, x: u16, y: u16) -> Option<Direction> {
        let dx = self.axis(x, self.invert_x);
        let dy = self.axis(y, self.invert_y);

        if self.active.is_some() {
            if dx.abs() <= RELEASE_THRESHOLD && dy.abs() <= RELEASE_THRESHOLD {
                self.active = None;
            }
            return None;
        }

        let horizontal = if dx <= -TILT_THRESHOLD {
            Some(Direction::Left)
        } else if dx >= TILT_THRESHOLD {
            Some(Direction::Right)
        } else {
            None
        };
        let vertical = if dy <= -TILT_THRESHOLD {
            Some(Direction::Up)
        } else if dy >= TILT_THRESHOLD {
            Some(Direction::Down)
        } else {
            None
        };

        let direction = match (horizontal, vertical) {
            (Some(h), Some(v)) => {
                if dx.abs() >= dy.abs() {
                    Some(h)
                } else {
                    Some(v)
                }
            }
            (Some(h), None) => Some(h),
            (None, Some(v)) => Some(v),
            (None, None) => None,
        }?;
        self.active = Some(direction);
        Some(direction)
    }

    fn axis(&self, raw: u16, invert: bool) -> i32 {
        let centered = raw as i32 - ADC_CENTER as i32;
        if invert { -centered } else { centered }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centre_and_small_wobble_do_not_move() {
        let mut stick = JoystickDecoder::new(false, false);
        for _ in 0..10 {
            assert_eq!(stick.update(ADC_CENTER, ADC_CENTER), None);
        }
        // Just below the tilt threshold.
        assert_eq!(stick.update(ADC_CENTER - 700, ADC_CENTER + 700), None);
    }

    #[test]
    fn raw_axes_map_low_to_left_up_and_high_to_right_down() {
        let mut stick = JoystickDecoder::new(false, false);
        assert_eq!(stick.update(0, ADC_CENTER), Some(Direction::Left));
        stick.update(ADC_CENTER, ADC_CENTER);
        assert_eq!(stick.update(4095, ADC_CENTER), Some(Direction::Right));
        stick.update(ADC_CENTER, ADC_CENTER);
        assert_eq!(stick.update(ADC_CENTER, 0), Some(Direction::Up));
        stick.update(ADC_CENTER, ADC_CENTER);
        assert_eq!(stick.update(ADC_CENTER, 4095), Some(Direction::Down));
    }

    #[test]
    fn invert_flags_flip_both_axes() {
        let mut stick = JoystickDecoder::new(true, true);
        assert_eq!(stick.update(0, ADC_CENTER), Some(Direction::Right));
        stick.update(ADC_CENTER, ADC_CENTER);
        assert_eq!(stick.update(ADC_CENTER, 0), Some(Direction::Down));
        stick.update(ADC_CENTER, ADC_CENTER);
        assert_eq!(stick.update(ADC_CENTER, 4095), Some(Direction::Up));
    }

    #[test]
    fn a_held_push_fires_once_until_the_stick_returns_to_centre() {
        let mut stick = JoystickDecoder::new(false, false);
        assert_eq!(stick.update(4095, ADC_CENTER), Some(Direction::Right));
        for _ in 0..20 {
            assert_eq!(stick.update(4095, ADC_CENTER), None);
        }
        // Moving straight to another tilt without passing through the release
        // band does not fire again.
        assert_eq!(stick.update(ADC_CENTER, 4095), None);
        // Releasing into the band re-arms the stick, but only a new tilt fires.
        assert_eq!(stick.update(ADC_CENTER + 100, ADC_CENTER), None);
        assert!(!stick.is_active());
        assert_eq!(stick.update(ADC_CENTER, 4095), Some(Direction::Down));
    }

    #[test]
    fn diagonal_push_picks_the_stronger_axis() {
        let mut stick = JoystickDecoder::new(false, false);
        // Much more right than up.
        assert_eq!(stick.update(4095, 900), Some(Direction::Right));
        stick.update(ADC_CENTER, ADC_CENTER);
        // More up than right.
        assert_eq!(stick.update(3200, 0), Some(Direction::Up));
        stick.update(ADC_CENTER, ADC_CENTER);
        // Equal tilt picks horizontal for a stable result.
        assert_eq!(stick.update(4095, 1), Some(Direction::Right));
    }
}
