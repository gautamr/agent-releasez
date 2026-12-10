//! Text from the repository being read, made safe before it enters the facts (SPEC §4.2).

/// Turns untrusted bytes into text that cannot carry a terminal or workflow command.
///
/// Invalid UTF-8 becomes U+FFFD, and so does every control character other than `\n` (Unicode
/// category Cc, including tab and `\r`) and every format character (category Cf, including
/// bidirectional overrides and zero-width characters).
///
/// ```
/// use arz_core::untrusted_text;
///
/// assert_eq!(untrusted_text(b"a\tb\r\n\xff\x1b[31m"), "a\u{FFFD}b\u{FFFD}\n\u{FFFD}\u{FFFD}[31m");
/// assert_eq!(untrusted_text("x\u{202E}y".as_bytes()), "x\u{FFFD}y");
/// ```
#[must_use]
pub fn untrusted_text(bytes: &[u8]) -> String {
    clean(&String::from_utf8_lossy(bytes))
}

/// The same as [`untrusted_text`] for text that is already valid UTF-8.
#[must_use]
pub fn clean(text: &str) -> String {
    text.chars()
        .map(|character| {
            if is_unsafe(character) {
                char::REPLACEMENT_CHARACTER
            } else {
                character
            }
        })
        .collect()
}

fn is_unsafe(character: char) -> bool {
    (character.is_control() && character != '\n') || is_format(character)
}

/// Unicode general category Cf (format), as of Unicode 16.0.
const FORMAT_RANGES: [(u32, u32); 21] = [
    (0x00AD, 0x00AD),
    (0x0600, 0x0605),
    (0x061C, 0x061C),
    (0x06DD, 0x06DD),
    (0x070F, 0x070F),
    (0x0890, 0x0891),
    (0x08E2, 0x08E2),
    (0x180E, 0x180E),
    (0x200B, 0x200F),
    (0x202A, 0x202E),
    (0x2060, 0x2064),
    (0x2066, 0x206F),
    (0xFEFF, 0xFEFF),
    (0xFFF9, 0xFFFB),
    (0x110BD, 0x110BD),
    (0x110CD, 0x110CD),
    (0x13430, 0x1343F),
    (0x1BCA0, 0x1BCA3),
    (0x1D173, 0x1D17A),
    (0xE0001, 0xE0001),
    (0xE0020, 0xE007F),
];

pub(crate) fn is_format(character: char) -> bool {
    let code = u32::from(character);
    FORMAT_RANGES
        .iter()
        .any(|&(first, last)| (first..=last).contains(&code))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::untrusted_text;

    #[test]
    fn keeps_newlines_and_ordinary_text() {
        assert_eq!(
            untrusted_text("héllo\nwörld ✓".as_bytes()),
            "héllo\nwörld ✓"
        );
    }

    #[test]
    fn replaces_zero_width_and_bidirectional_characters() {
        assert_eq!(
            untrusted_text("a\u{200B}b\u{2066}c\u{FEFF}".as_bytes()),
            "a\u{FFFD}b\u{FFFD}c\u{FFFD}"
        );
    }

    proptest! {
        #[test]
        fn output_has_no_control_or_format_character_but_newline(bytes in prop::collection::vec(any::<u8>(), 0..64)) {
            let text = untrusted_text(&bytes);
            prop_assert!(text.chars().all(|c| c == '\n' || !super::is_unsafe(c)));
        }

        #[test]
        fn cleaning_is_idempotent(bytes in prop::collection::vec(any::<u8>(), 0..64)) {
            let once = untrusted_text(&bytes);
            prop_assert_eq!(untrusted_text(once.as_bytes()), once.clone());
        }
    }
}
