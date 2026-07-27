//! Username ⇄ email mapping.
//!
//! Supabase GoTrue identifies users by email and has no username-only mode, but
//! this app's login screen asks for a username. The gap is bridged here: a
//! username is mapped onto a synthetic address in a reserved domain
//! (`alice` → `alice@expense.invalid`) which is what GoTrue actually stores.
//!
//! Doing it this way keeps every security property of GoTrue — server-side
//! password hashing, JWT issuance, refresh tokens, and therefore `auth.uid()`
//! and every RLS policy — while the address stays an implementation detail the
//! user never sees or types.
//!
//! Uniqueness comes free: GoTrue already enforces one account per email, so two
//! people cannot claim the same username.
//!
//! ## Why `.invalid`
//!
//! These addresses must never be deliverable — nobody owns them, and mail sent
//! to one would bounce or reach a stranger. `.invalid` is reserved by RFC 2606
//! precisely for this: it is guaranteed never to resolve.
//!
//! The choice is also constrained from the other side. GoTrue validates the
//! domain on signup and **rejects both `.local` and `example.com`**, so neither
//! of the obvious candidates works. `.invalid` is accepted and undeliverable,
//! which is the pair of properties needed here.

/// Reserved domain for synthetic addresses.
///
/// Changing this orphans every existing account: the stored address would no
/// longer be derivable from the username, and those users could not sign in.
pub const EMAIL_DOMAIN: &str = "expense.invalid";

const MIN_LEN: usize = 3;
const MAX_LEN: usize = 30;

/// Why a username was rejected. An enum rather than a `String` so the login
/// view cannot forget to handle a case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsernameError {
    Empty,
    TooShort,
    TooLong,
    InvalidCharacter,
    MustStartWithLetter,
}

impl std::fmt::Display for UsernameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UsernameError::Empty => write!(f, "Enter a username."),
            UsernameError::TooShort => {
                write!(f, "Username must be at least {MIN_LEN} characters.")
            }
            UsernameError::TooLong => {
                write!(f, "Username must be at most {MAX_LEN} characters.")
            }
            UsernameError::InvalidCharacter => write!(
                f,
                "Username may only contain letters, numbers, dots, underscores and hyphens."
            ),
            UsernameError::MustStartWithLetter => {
                write!(f, "Username must start with a letter.")
            }
        }
    }
}

/// Validate and normalize a username to its canonical (lowercase) form.
///
/// Normalizing on the way in is what makes `Alice` and `alice` the same
/// account. Without it, case alone would silently create a second user, since
/// the derived addresses would differ.
pub fn normalize(raw: &str) -> Result<String, UsernameError> {
    let trimmed = raw.trim();

    if trimmed.is_empty() {
        return Err(UsernameError::Empty);
    }

    // Counted in `char`s, not bytes, so a multi-byte character is one unit.
    let length = trimmed.chars().count();
    if length < MIN_LEN {
        return Err(UsernameError::TooShort);
    }
    if length > MAX_LEN {
        return Err(UsernameError::TooLong);
    }

    // ASCII-only: the derived string has to be a valid email local-part, and
    // restricting the alphabet also rules out homoglyph lookalikes claiming a
    // visually identical username.
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(UsernameError::InvalidCharacter);
    }

    if !trimmed
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic())
    {
        return Err(UsernameError::MustStartWithLetter);
    }

    Ok(trimmed.to_ascii_lowercase())
}

/// Map a **normalized** username to the address GoTrue stores.
pub fn to_email(username: &str) -> String {
    format!("{username}@{EMAIL_DOMAIN}")
}

/// Recover the username from a stored address, for display.
///
/// Falls back to the whole string if the domain does not match, so an account
/// created with a real email (say, before this change) still shows something
/// sensible instead of a blank header.
pub fn from_email(email: &str) -> &str {
    email
        .strip_suffix(&format!("@{EMAIL_DOMAIN}"))
        .unwrap_or(email)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_case_and_surrounding_space() {
        assert_eq!(normalize("  Alice  ").unwrap(), "alice");
        assert_eq!(normalize("ALICE").unwrap(), "alice");
    }

    #[test]
    fn case_variants_map_to_one_account() {
        let a = to_email(&normalize("Alice").unwrap());
        let b = to_email(&normalize("aLiCe").unwrap());
        assert_eq!(a, b);
    }

    #[test]
    fn accepts_allowed_punctuation() {
        assert!(normalize("a.b_c-d1").is_ok());
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(normalize("   "), Err(UsernameError::Empty));
        assert_eq!(normalize("ab"), Err(UsernameError::TooShort));
        assert_eq!(normalize(&"a".repeat(31)), Err(UsernameError::TooLong));
        assert_eq!(normalize("alice@x"), Err(UsernameError::InvalidCharacter));
        assert_eq!(normalize("alice bob"), Err(UsernameError::InvalidCharacter));
        assert_eq!(normalize("1alice"), Err(UsernameError::MustStartWithLetter));
        assert_eq!(normalize(".alice"), Err(UsernameError::MustStartWithLetter));
    }

    #[test]
    fn rejects_non_ascii_lookalikes() {
        // Cyrillic 'а' is not ASCII 'a'; allowing it would let two accounts
        // share one apparent name.
        assert_eq!(normalize("аlice"), Err(UsernameError::InvalidCharacter));
    }

    #[test]
    fn email_round_trips() {
        let email = to_email(&normalize("Alice").unwrap());
        assert_eq!(email, "alice@expense.invalid");
        assert_eq!(from_email(&email), "alice");
    }

    #[test]
    fn from_email_passes_through_foreign_domains() {
        assert_eq!(from_email("someone@gmail.com"), "someone@gmail.com");
    }
}
