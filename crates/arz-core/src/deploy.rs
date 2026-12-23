//! Deploy tags (SPEC §3.3, §6 rule 5): their names, the message `arz tag` writes, and reading the
//! build number back from a tag that came from the repository, which is untrusted.
//!
//! A deploy tag is `deploy/<component>/<environment>/<YYYYMMDDTHHMMSSZ>`, annotated, on the deployed
//! commit. The timestamp is fixed width, so the newest tag of an environment is the greatest name
//! in byte order. The core never reads the clock: the caller passes the seconds.

use crate::rfc3339_utc;

/// The longest confirmation recorded, in characters.
const MAX_CONFIRMATION: usize = 512;
/// The longest build number, in bytes.
const MAX_BUILD: usize = 64;

/// The UTC time of a confirmation as `YYYYMMDDTHHMMSSZ`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Stamp(String);

impl Stamp {
    /// The stamp of a second since the Unix epoch, or `None` outside years 0000 to 9999.
    ///
    /// ```
    /// use arz_core::deploy::Stamp;
    ///
    /// assert_eq!(Stamp::at(1_796_379_300).unwrap().as_str(), "20261204T101500Z");
    /// ```
    #[must_use]
    pub fn at(seconds: i64) -> Option<Self> {
        rfc3339_utc(seconds).map(|text| Self(text.replace(['-', ':'], "")))
    }

    /// A stamp as written: eight digits, `T`, six digits, `Z`, naming a second that exists.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        let shaped = bytes.len() == 16
            && bytes.iter().enumerate().all(|(at, byte)| match at {
                8 => *byte == b'T',
                15 => *byte == b'Z',
                _ => byte.is_ascii_digit(),
            });
        let number = |from: usize, to: usize| {
            text.get(from..to)
                .and_then(|digits| digits.parse::<u32>().ok())
        };
        let exists = || -> Option<bool> {
            let (year, month, day) = (number(0, 4)?, number(4, 6)?, number(6, 8)?);
            let (hour, minute, second) = (number(9, 11)?, number(11, 13)?, number(13, 15)?);
            Some(
                (1..=12).contains(&month)
                    && (1..=days_in_month(year, month)).contains(&day)
                    && hour < 24
                    && minute < 60
                    && second < 60,
            )
        };
        (shaped && exists() == Some(true)).then(|| Self(text.to_owned()))
    }

    /// The stamp as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The days of a month of the proleptic Gregorian calendar.
const fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// What every deploy tag of a component and environment starts with.
#[must_use]
pub fn tag_prefix(component: &str, environment: &str) -> String {
    format!("deploy/{component}/{environment}/")
}

/// The deploy tag of a component and environment at `stamp`.
#[must_use]
pub fn tag_name(component: &str, environment: &str, stamp: &Stamp) -> String {
    format!("{}{}", tag_prefix(component, environment), stamp.as_str())
}

/// Whether `name` is a deploy tag of the component and environment, as `arz tag` writes it.
#[must_use]
pub fn is_tag_of(name: &str, component: &str, environment: &str) -> bool {
    name.strip_prefix(&tag_prefix(component, environment))
        .and_then(Stamp::parse)
        .is_some()
}

/// Who or what confirmed a deploy: one line of text, such as a workflow run's URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirmation(String);

/// Why a confirmation is not accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotConfirmed {
    /// None was given, or only spaces: the deploy is not confirmed.
    Missing,
    /// It is not one line of printable text, or is too long; the message says which.
    Invalid(String),
}

impl Confirmation {
    /// Accepts one line of printable text, trimmed, of at most 512 characters. A line break
    /// would let a confirmation add a trailer of its own, such as a forged build number.
    ///
    /// # Errors
    ///
    /// [`NotConfirmed::Missing`] for nothing or spaces, [`NotConfirmed::Invalid`] otherwise.
    pub fn parse(given: Option<&str>) -> Result<Self, NotConfirmed> {
        let text = given.map_or("", str::trim);
        if text.is_empty() {
            Err(NotConfirmed::Missing)
        } else if text.chars().any(char::is_control)
            || crate::untrusted_text(text.as_bytes()) != text
        {
            Err(NotConfirmed::Invalid(
                "the confirmation must be one line with no control or format characters".to_owned(),
            ))
        } else if text.chars().count() > MAX_CONFIRMATION {
            Err(NotConfirmed::Invalid(format!(
                "the confirmation is longer than {MAX_CONFIRMATION} characters"
            )))
        } else {
            Ok(Self(text.to_owned()))
        }
    }

    /// The confirmation as given, trimmed.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A store or beta build number: 1 to 64 of `A-Z a-z 0-9 . _ + -`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildNumber(String);

impl BuildNumber {
    /// The build number, if `text` is one.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let valid = !text.is_empty()
            && text.len() <= MAX_BUILD
            && text
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._+-".contains(&byte));
        valid.then(|| Self(text.to_owned()))
    }

    /// The build number as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The message of a deploy tag: a fixed subject, then the trailers `Confirmed-by` and, for an
/// upload, `Build`.
#[must_use]
pub fn message(
    component: &str,
    environment: &str,
    confirmation: &Confirmation,
    build: Option<&BuildNumber>,
) -> String {
    let build = build.map_or_else(String::new, |build| format!("\nBuild: {}", build.as_str()));
    format!(
        "Deploy of {component} to {environment}\n\nConfirmed-by: {}{build}\n",
        confirmation.as_str()
    )
}

/// Why a tag message is not one `arz tag` writes for the component and environment: the
/// subject, exactly one `Confirmed-by` line with a value, and at most one valid `Build` line.
///
/// # Errors
///
/// What is wrong with it, in words.
pub fn check_message(message: &str, component: &str, environment: &str) -> Result<(), Malformed> {
    let subject = format!("Deploy of {component} to {environment}");
    let confirmations = message
        .lines()
        .filter_map(|line| line.strip_prefix("Confirmed-by:"))
        .filter(|value| !value.trim().is_empty())
        .count();
    if message.lines().next() != Some(subject.as_str()) {
        Err(Malformed(format!(
            "its message does not start with {subject:?}"
        )))
    } else if confirmations != 1 {
        Err(Malformed(
            "its message does not have exactly one Confirmed-by line".to_owned(),
        ))
    } else {
        build_of(message).map(|_| ())
    }
}

/// A deploy tag message whose build trailer arz cannot read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Malformed(pub String);

/// The build number a deploy tag's message carries: none, or exactly one valid `Build:` line.
///
/// # Errors
///
/// Several `Build:` lines, or one whose value is not a build number.
pub fn build_of(message: &str) -> Result<Option<BuildNumber>, Malformed> {
    let values: Vec<&str> = message
        .lines()
        .filter_map(|line| line.strip_prefix("Build:"))
        .map(str::trim)
        .collect();
    match values.as_slice() {
        [] => Ok(None),
        [value] => BuildNumber::parse(value)
            .map(Some)
            .ok_or_else(|| Malformed("its Build trailer is not a build number".to_owned())),
        _ => Err(Malformed("it has more than one Build trailer".to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{
        BuildNumber, Confirmation, Malformed, NotConfirmed, Stamp, build_of, check_message,
        is_tag_of, message, tag_name,
    };

    #[test]
    fn a_stamp_is_the_utc_second_with_fixed_width() {
        assert_eq!(Stamp::at(0).unwrap().as_str(), "19700101T000000Z");
        assert_eq!(
            Stamp::at(1_767_236_400).unwrap().as_str(),
            "20260101T030000Z"
        );
        assert_eq!(Stamp::at(i64::MAX), None);
        assert!(Stamp::parse("20260101T030000Z").is_some());
        for bad in [
            "2026-01-01T03:00:00Z",
            "20260101T030000",
            "latest",
            "20260101X030000Z",
            "",
            "20261340T000000Z",
            "20260230T000000Z",
            "20250229T000000Z",
            "20260101T240000Z",
            "20260101T006000Z",
        ] {
            assert_eq!(Stamp::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn deploy_tag_names_are_recognised_exactly() {
        let name = tag_name("api", "production", &Stamp::at(0).unwrap());
        assert_eq!(name, "deploy/api/production/19700101T000000Z");
        assert!(is_tag_of(&name, "api", "production"));
        assert!(!is_tag_of(&name, "api", "prod"));
        assert!(!is_tag_of(
            "deploy/api/production/latest",
            "api",
            "production"
        ));
        assert!(!is_tag_of(
            "deploy/api/production/19700101T000000Z/x",
            "api",
            "production"
        ));
    }

    #[test]
    fn a_confirmation_is_one_printable_line() {
        assert_eq!(Confirmation::parse(None), Err(NotConfirmed::Missing));
        assert_eq!(Confirmation::parse(Some("  ")), Err(NotConfirmed::Missing));
        assert_eq!(
            Confirmation::parse(Some(" https://ci.example.test/runs/1 "))
                .unwrap()
                .as_str(),
            "https://ci.example.test/runs/1"
        );
        for bad in [
            "run 1\nBuild: 9",
            "a\rb",
            "a\u{1b}[31m",
            "a\u{202e}b",
            "a\u{200b}b",
        ] {
            assert!(
                matches!(
                    Confirmation::parse(Some(bad)),
                    Err(NotConfirmed::Invalid(_))
                ),
                "{bad:?}"
            );
        }
        assert!(matches!(
            Confirmation::parse(Some(&"x".repeat(513))),
            Err(NotConfirmed::Invalid(_))
        ));
    }

    #[test]
    fn build_numbers_are_short_and_plain() {
        for good in ["42", "1.2.3", "2026.12.23+45", "beta-7_b"] {
            assert!(BuildNumber::parse(good).is_some(), "{good}");
        }
        for bad in ["", "4 2", "42\n", "../42", "a\u{1b}", &"9".repeat(65)] {
            assert_eq!(BuildNumber::parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn only_the_message_arz_tag_writes_is_accepted() {
        let written = message(
            "api",
            "production",
            &Confirmation::parse(Some("run 1")).unwrap(),
            None,
        );
        assert_eq!(check_message(&written, "api", "production"), Ok(()));
        assert!(check_message(&written, "api", "staging").is_err());
        assert!(check_message("Deploy of api to production\n", "api", "production").is_err());
        assert!(
            check_message(
                "Deploy of api to production\n\nConfirmed-by: a\nConfirmed-by: b\n",
                "api",
                "production"
            )
            .is_err()
        );
        assert!(
            check_message(
                "Deploy of api to production\n\nConfirmed-by: a\nBuild: x y\n",
                "api",
                "production"
            )
            .is_err()
        );
        assert!(Stamp::parse("20240229T235959Z").is_some());
    }

    #[test]
    fn the_build_is_read_back_strictly() {
        assert_eq!(build_of("Deploy of a to b\n\nConfirmed-by: x\n"), Ok(None));
        assert!(matches!(
            build_of("Build: 1\nBuild: 2\n"),
            Err(Malformed(_))
        ));
        assert!(matches!(build_of("Build: not one\n"), Err(Malformed(_))));
    }

    proptest! {
        // What arz tag writes, arz reads back: the build number, and no build when none was
        // given, whatever the confirmation says.
        #[test]
        fn the_message_round_trips_its_build(
            confirmation in "[ -~]{1,80}",
            build in proptest::option::of("[A-Za-z0-9._+-]{1,64}"),
        ) {
            prop_assume!(!confirmation.trim().is_empty());
            let confirmation = Confirmation::parse(Some(&confirmation)).unwrap();
            let build = build.map(|text| BuildNumber::parse(&text).unwrap());
            let written = message("api", "production", &confirmation, build.as_ref());
            prop_assert_eq!(build_of(&written), Ok(build));
        }

        // The stamp sorts as time does, so the newest deploy is the greatest name.
        #[test]
        fn stamps_sort_as_time_does(a in 0_i64..253_402_300_799, b in 0_i64..253_402_300_799) {
            prop_assert_eq!(a.cmp(&b), Stamp::at(a).unwrap().cmp(&Stamp::at(b).unwrap()));
        }
    }
}
