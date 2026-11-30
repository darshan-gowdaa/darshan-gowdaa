use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContactFormInput {
    pub name: String,
    pub email: String,
    pub subject: String,
    pub message: String,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ContactValidationError {
    #[error("Name is required")]
    NameRequired,
    #[error("Name must be at least 2 characters")]
    NameTooShort,
    #[error("Email is required")]
    EmailRequired,
    #[error("Please enter a valid email address")]
    EmailInvalid,
    #[error("Subject is required")]
    SubjectRequired,
    #[error("Subject must be at least 5 characters")]
    SubjectTooShort,
    #[error("Message is required")]
    MessageRequired,
    #[error("Message must be at least 10 characters")]
    MessageTooShort,
}

/// Validates contact form fields using the exact rules from the original React form.
pub fn validate_contact_form(input: &ContactFormInput) -> Result<(), ContactValidationError> {
    if input.name.trim().is_empty() {
        return Err(ContactValidationError::NameRequired);
    }
    if input.name.chars().count() < 2 {
        return Err(ContactValidationError::NameTooShort);
    }

    let email_trimmed = input.email.trim();
    if email_trimmed.is_empty() {
        return Err(ContactValidationError::EmailRequired);
    }
    if !is_valid_email(&input.email) {
        return Err(ContactValidationError::EmailInvalid);
    }

    if input.subject.trim().is_empty() {
        return Err(ContactValidationError::SubjectRequired);
    }
    if input.subject.chars().count() < 5 {
        return Err(ContactValidationError::SubjectTooShort);
    }

    if input.message.trim().is_empty() {
        return Err(ContactValidationError::MessageRequired);
    }
    if input.message.chars().count() < 10 {
        return Err(ContactValidationError::MessageTooShort);
    }

    Ok(())
}

/// Matches JS `/^[^\s@]+@[^\s@]+\.[^\s@]+$/`.
fn is_valid_email(value: &str) -> bool {
    if value.chars().any(char::is_whitespace) || value.contains('@').not() {
        return false;
    }
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    if local.is_empty() || domain.is_empty() || domain.contains('@') {
        return false;
    }
    let Some((host, tld)) = domain.split_once('.') else {
        return false;
    };
    !host.is_empty() && !tld.is_empty()
}

trait BoolExt {
    fn not(self) -> bool;
}
impl BoolExt for bool {
    fn not(self) -> bool {
        !self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_input() -> ContactFormInput {
        ContactFormInput {
            name: "Darshan".into(),
            email: "darshan@example.com".into(),
            subject: "Collaboration".into(),
            message: "Let us build something awesome in Rust.".into(),
        }
    }

    #[test]
    fn accepts_valid_contact_form() {
        assert!(validate_contact_form(&valid_input()).is_ok());
    }

    #[test]
    fn rejects_empty_or_short_name() {
        let mut form = valid_input();
        form.name = "   ".into();
        assert_eq!(
            validate_contact_form(&form),
            Err(ContactValidationError::NameRequired)
        );

        form.name = "A".into();
        assert_eq!(
            validate_contact_form(&form),
            Err(ContactValidationError::NameTooShort)
        );
    }

    #[test]
    fn rejects_invalid_emails() {
        let mut form = valid_input();
        form.email = "".into();
        assert_eq!(
            validate_contact_form(&form),
            Err(ContactValidationError::EmailRequired)
        );

        for bad in ["plain", "a@b", "a@b.", "@b.com", "a b@c.com", "a@b@c.com"] {
            form.email = bad.into();
            assert_eq!(
                validate_contact_form(&form),
                Err(ContactValidationError::EmailInvalid),
                "expected invalid email for {bad}"
            );
        }
    }

    #[test]
    fn rejects_short_subject_and_message() {
        let mut form = valid_input();
        form.subject = "Hi".into();
        assert_eq!(
            validate_contact_form(&form),
            Err(ContactValidationError::SubjectTooShort)
        );

        form = valid_input();
        form.message = "Too short".into();
        assert_eq!(
            validate_contact_form(&form),
            Err(ContactValidationError::MessageTooShort)
        );
    }
}
