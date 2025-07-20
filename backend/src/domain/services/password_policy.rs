//! Password Policy service definition.

use crate::error::PasswordPolicyError;

/// Password Policy Domain Service
///
/// Uses zxcvbn crate to validate password strength.
#[derive(Debug, Clone, Copy)]
pub struct PasswordPolicy;

impl PasswordPolicy {
    /// Validates the password against the policy.
    ///
    /// # Arguments
    /// - `password` - The password to validate in plain text.
    /// - `user_inputs` - Additional user inputs to consider for validation, such as username or email.
    ///
    /// # Errors
    /// Returns a `PasswordPolicyError` if the password is too weak.
    pub fn validate(
        password: impl AsRef<str>,
        user_inputs: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Result<(), PasswordPolicyError> {
        // Use zxcvbn to validate password strength
        let password = password.as_ref();
        let user_inputs = user_inputs
            .into_iter()
            .map(|input| input.as_ref().to_string())
            .collect::<Vec<_>>();

        // Convert to &[&str] for zxcvbn
        let user_refs: Vec<&str> = user_inputs.iter().map(String::as_str).collect();

        // Calculate
        let result = zxcvbn::zxcvbn(password, &user_refs);
        if result.score() < zxcvbn::Score::Three {
            // Return feedback via error
            let feedback = result.feedback().ok_or_else(|| {
                PasswordPolicyError::InternalError(
                    "Password feedback is missing, which is unexpected.".to_string(),
                )
            })?;

            Err(PasswordPolicyError::TooWeak {
                score: result.score().into(),
                warning: feedback.warning(),
                suggestions: feedback.suggestions().to_vec(),
            })
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::PasswordPolicyError;

    // const with explicit type to prevent type inference errors
    const EMPTY_STR_ARRAY: [&str; 0] = [];

    #[test]
    fn valid_password_passes_policy() {
        let result = PasswordPolicy::validate("TrickyP@ssw0rd123!", ["user", "email"]);
        assert!(result.is_ok());
    }

    #[test]
    fn weak_password_fails_policy() {
        let result = PasswordPolicy::validate("1234", ["user", "email"]);
        assert!(matches!(result, Err(PasswordPolicyError::TooWeak { .. })));
    }

    #[test]
    fn password_similar_to_username_fails() {
        let result = PasswordPolicy::validate("username123", ["username"]);
        assert!(matches!(result, Err(PasswordPolicyError::TooWeak { .. })));
    }

    #[test]
    fn completely_random_password_passes() {
        let result = PasswordPolicy::validate("u8@iG*3Lp!rTf2z", EMPTY_STR_ARRAY);
        assert!(result.is_ok());
    }

    #[test]
    fn empty_password_panics_or_fails_safely() {
        let result = PasswordPolicy::validate("", EMPTY_STR_ARRAY);
        assert!(matches!(result, Err(PasswordPolicyError::TooWeak { .. })));
    }

    #[test]
    fn error_contains_feedback_suggestions() {
        let result = PasswordPolicy::validate("1234", EMPTY_STR_ARRAY);
        if let Err(PasswordPolicyError::TooWeak {
            warning,
            suggestions,
            ..
        }) = result
        {
            assert!(warning.is_some());
            assert!(!suggestions.is_empty());
        } else {
            panic!("Expected TooWeak error");
        }
    }
}
