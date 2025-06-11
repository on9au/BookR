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
