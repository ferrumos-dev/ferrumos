//! Bounded line editor fed one character at a time.
//!
//! Text storage is delegated to [`InputLine`], the UTF-8 buffer shared with
//! the other console consumers. This layer only maps characters to shell
//! events and remembers whether the line overflowed.

use crate::drivers::console::{InputLine, LineError};

/// Maximum number of UTF-8 bytes kept for one command line.
///
/// An accented character such as `é` takes two bytes, so a line may hold
/// fewer than `MAX_LINE_LEN` characters.
pub const MAX_LINE_LEN: usize = 128;

/// Result of feeding one character to the [`LineEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEvent {
    /// The character was added and should be echoed.
    Echo(char),
    /// The last character was removed and should be erased on screen.
    Erase,
    /// The line is complete and ready to be executed.
    Submit,
    /// Nothing changed: control character, backspace on an empty line or
    /// character refused because the line is full.
    Ignored,
}

/// Fixed-capacity UTF-8 buffer holding the line being typed.
///
/// Any non-control character is stored, including accented letters typed on
/// the AZERTY layout. Backspace removes one whole character, never part of
/// its encoding. A character that does not fit in [`MAX_LINE_LEN`] bytes is
/// refused and the line is marked as overflowed until [`LineEditor::clear`]
/// is called.
pub struct LineEditor {
    line: InputLine<MAX_LINE_LEN>,
    overflowed: bool,
}

impl Default for LineEditor {
    fn default() -> Self {
        Self::new()
    }
}

impl LineEditor {
    /// Creates an empty line.
    pub const fn new() -> Self {
        Self {
            line: InputLine::new(),
            overflowed: false,
        }
    }

    /// Feeds one character and reports what the caller should display.
    ///
    /// `'\n'` and `'\r'` submit the line; `'\x08'` (backspace) and `'\x7f'`
    /// (delete) remove the last character. Other control characters are
    /// ignored.
    pub fn push(&mut self, c: char) -> LineEvent {
        match c {
            '\n' | '\r' => LineEvent::Submit,
            '\x08' | '\x7f' => match self.line.pop() {
                Some(_) => LineEvent::Erase,
                None => LineEvent::Ignored,
            },
            _ => match self.line.push(c) {
                Ok(()) => LineEvent::Echo(c),
                Err(LineError::Full) => {
                    self.overflowed = true;
                    LineEvent::Ignored
                }
                Err(LineError::ControlCharacter) => LineEvent::Ignored,
            },
        }
    }

    /// Returns the current content of the line.
    pub fn as_str(&self) -> &str {
        self.line.as_str()
    }

    /// Returns the number of characters in the line.
    ///
    /// This is the number of cells to erase on screen, which differs from
    /// the byte length as soon as the line holds a non-ASCII character.
    pub fn char_count(&self) -> usize {
        self.line.as_str().chars().count()
    }

    /// Returns `true` if characters were refused because the line was full.
    pub fn overflowed(&self) -> bool {
        self.overflowed
    }

    /// Empties the line and resets the overflow flag.
    pub fn clear(&mut self) {
        self.line.clear();
        self.overflowed = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printable_characters_are_stored_and_echoed() {
        let mut line = LineEditor::new();
        assert_eq!(line.push('h'), LineEvent::Echo('h'));
        assert_eq!(line.push('i'), LineEvent::Echo('i'));
        assert_eq!(line.as_str(), "hi");
    }

    #[test]
    fn newline_and_carriage_return_submit() {
        let mut line = LineEditor::new();
        assert_eq!(line.push('\n'), LineEvent::Submit);
        assert_eq!(line.push('\r'), LineEvent::Submit);
    }

    #[test]
    fn backspace_removes_last_character() {
        let mut line = LineEditor::new();
        line.push('a');
        line.push('b');
        assert_eq!(line.push('\x08'), LineEvent::Erase);
        assert_eq!(line.push('\x7f'), LineEvent::Erase);
        assert_eq!(line.as_str(), "");
        assert_eq!(line.push('\x08'), LineEvent::Ignored);
    }

    #[test]
    fn control_characters_are_ignored() {
        let mut line = LineEditor::new();
        assert_eq!(line.push('\t'), LineEvent::Ignored);
        assert_eq!(line.push('\x1b'), LineEvent::Ignored);
        assert_eq!(line.push('\u{85}'), LineEvent::Ignored);
        assert_eq!(line.as_str(), "");
        assert!(!line.overflowed());
    }

    #[test]
    fn accented_characters_are_stored_and_echoed() {
        let mut line = LineEditor::new();
        assert_eq!(line.push('é'), LineEvent::Echo('é'));
        assert_eq!(line.push('à'), LineEvent::Echo('à'));
        assert_eq!(line.push('€'), LineEvent::Echo('€'));
        assert_eq!(line.as_str(), "éà€");
        assert_eq!(line.char_count(), 3);
    }

    #[test]
    fn backspace_removes_a_whole_accented_character() {
        let mut line = LineEditor::new();
        for c in "heé".chars() {
            line.push(c);
        }
        assert_eq!(line.push('\x08'), LineEvent::Erase);
        assert_eq!(line.as_str(), "he");
        line.push('l');
        line.push('p');
        assert_eq!(line.as_str(), "help");
    }

    #[test]
    fn multibyte_character_that_does_not_fit_is_refused_whole() {
        let mut line = LineEditor::new();
        for _ in 0..MAX_LINE_LEN - 1 {
            line.push('x');
        }
        assert_eq!(line.push('é'), LineEvent::Ignored);
        assert!(line.overflowed());
        assert_eq!(line.as_str().len(), MAX_LINE_LEN - 1);
        assert_eq!(line.push('x'), LineEvent::Echo('x'));
        assert_eq!(line.as_str().len(), MAX_LINE_LEN);
    }

    #[test]
    fn full_line_refuses_characters_and_flags_overflow() {
        let mut line = LineEditor::new();
        for _ in 0..MAX_LINE_LEN {
            assert_eq!(line.push('x'), LineEvent::Echo('x'));
        }
        assert!(!line.overflowed());
        assert_eq!(line.push('y'), LineEvent::Ignored);
        assert!(line.overflowed());
        assert_eq!(line.as_str().len(), MAX_LINE_LEN);

        line.clear();
        assert!(!line.overflowed());
        assert_eq!(line.as_str(), "");
    }
}
