//! Telegram policy layer: flood backoff and the login state machine (F3).
//!
//! This crate is deliberately free of a Telegram client. It holds the two
//! decisions that every transport must make and that are hard to get right:
//!
//! * how long to wait after a `FLOOD_WAIT_X` error or a failed attempt, and
//! * which login step may follow which.
//!
//! The `grammers` transport that consumes these decisions is in [`transport`];
//! keeping the policy pure means it is fully unit-tested here without a network,
//! an account or a secret.

#![forbid(unsafe_code)]

pub mod transport;

use std::time::Duration;

/// Smallest backoff for a non-flood failure.
pub const DEFAULT_BASE_DELAY: Duration = Duration::from_secs(1);
/// Upper bound for any single backoff.
pub const DEFAULT_MAX_DELAY: Duration = Duration::from_secs(300);
/// Default share of the delay that jitter may add.
pub const DEFAULT_JITTER: f64 = 0.2;

/// Parses a Telegram flood-wait error name into seconds.
///
/// Accepts `FLOOD_WAIT_31` and `FLOOD_PREMIUM_WAIT_31`. Anything else, including
/// a missing or non-numeric suffix, yields `None`.
pub fn parse_flood_wait(name: &str) -> Option<u64> {
    let name = name.trim();
    for prefix in ["FLOOD_PREMIUM_WAIT_", "FLOOD_WAIT_"] {
        if let Some(suffix) = name.strip_prefix(prefix) {
            if suffix.is_empty() || !suffix.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            return suffix.parse::<u64>().ok();
        }
    }
    None
}

/// Backoff policy for failed attempts and flood waits.
#[derive(Debug, Clone, PartialEq)]
pub struct FloodPolicy {
    /// Backoff for the first non-flood failure; doubles per attempt.
    pub base_delay: Duration,
    /// Upper bound for a single wait.
    pub max_delay: Duration,
    /// Share of the delay that jitter may add, `0.0..=1.0`.
    pub jitter: f64,
}

impl Default for FloodPolicy {
    fn default() -> Self {
        Self {
            base_delay: DEFAULT_BASE_DELAY,
            max_delay: DEFAULT_MAX_DELAY,
            jitter: DEFAULT_JITTER,
        }
    }
}

impl FloodPolicy {
    /// Builds a policy; clamps `jitter` to `0.0..=1.0`.
    pub fn new(base_delay: Duration, max_delay: Duration, jitter: f64) -> Self {
        Self {
            base_delay,
            max_delay,
            jitter: jitter.clamp(0.0, 1.0),
        }
    }

    /// How long to wait after `attempt` (zero-based) failed.
    ///
    /// `flood_wait` is the parsed value of a `FLOOD_WAIT_X` error, if that is
    /// why the attempt failed; a flood wait replaces the exponential backoff
    /// because Telegram stated the required delay.
    ///
    /// `randomness` must be in `0.0..=1.0` and should come from a RNG; it scales
    /// the jitter so callers stay deterministic in tests.
    pub fn delay_for(&self, attempt: u32, flood_wait: Option<u64>, randomness: f64) -> Duration {
        let exponential = self
            .base_delay
            .as_secs()
            .saturating_mul(2u64.saturating_pow(attempt.min(20)));
        let base = match flood_wait {
            Some(secs) => secs,
            None => exponential,
        }
        .min(self.max_delay.as_secs());
        let randomness = randomness.clamp(0.0, 1.0);
        let extra = (base as f64 * self.jitter * randomness).round() as u64;
        Duration::from_secs(base + extra)
    }

    /// Whether a retry is worth attempting: a flood wait past `max_delay` is
    /// reported to the user instead of being silently retried forever.
    pub fn should_give_up(&self, flood_wait: Option<u64>) -> bool {
        flood_wait.is_some_and(|secs| secs > self.max_delay.as_secs())
    }
}

/// Where the login flow is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AuthState {
    /// Nothing sent yet.
    #[default]
    Fresh,
    /// A login code was requested for this phone number.
    CodeRequested {
        /// Phone number in international format.
        phone: String,
    },
    /// The code was accepted and a two-factor password is required.
    PasswordRequired {
        /// Phone number in international format.
        phone: String,
    },
    /// Logged in.
    Authorized {
        /// Telegram user id.
        user_id: i64,
    },
    /// A terminal failure; the flow must restart.
    Failed {
        /// Human-readable reason, never a secret.
        reason: String,
    },
}

impl AuthState {
    /// Whether the session is usable.
    pub const fn is_authorized(&self) -> bool {
        matches!(self, Self::Authorized { .. })
    }

    /// Whether no further step can follow.
    pub const fn is_terminal(&self) -> bool {
        matches!(self, Self::Authorized { .. } | Self::Failed { .. })
    }
}

/// Errors from an invalid login transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthError {
    /// The transition is not part of the flow.
    WrongState {
        /// State the flow is in.
        from: AuthState,
        /// State that was requested.
        to: AuthState,
    },
    /// The phone number has no leading `+` or is too short.
    InvalidPhone,
    /// The stored state is terminal and cannot be advanced.
    Terminal,
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrongState { from, to } => {
                write!(f, "login cannot go from {from:?} to {to:?}")
            }
            Self::InvalidPhone => write!(f, "phone number must start with + and have digits"),
            Self::Terminal => write!(f, "login state is terminal"),
        }
    }
}

impl std::error::Error for AuthError {}

/// Whether a phone number is acceptable for the login flow.
pub fn is_valid_phone(phone: &str) -> bool {
    let digits = phone.strip_prefix('+').unwrap_or("");
    digits.len() >= 7 && digits.bytes().all(|b| b.is_ascii_digit())
}

/// Advances the login flow, rejecting transitions that are not part of it.
///
/// ```text
/// Fresh ──request code──▶ CodeRequested ──submit code──▶ PasswordRequired
///                                                   └─────▶ Authorized
/// ```
///
/// Any active state may move to [`AuthState::Failed`]. [`AuthState::Authorized`]
/// and [`AuthState::Failed`] are terminal.
///
/// # Errors
///
/// Returns [`AuthError::InvalidPhone`] when the target state carries an invalid
/// phone number, [`AuthError::Terminal`] when the flow already ended, and
/// [`AuthError::WrongState`] for a transition that is not part of the flow.
pub fn advance(from: AuthState, to: AuthState) -> Result<AuthState, AuthError> {
    if from.is_terminal() {
        return Err(AuthError::Terminal);
    }
    if let AuthState::CodeRequested { phone } | AuthState::PasswordRequired { phone } = &to {
        if !is_valid_phone(phone) {
            return Err(AuthError::InvalidPhone);
        }
    }
    let legal = matches!(
        (&from, &to),
        (AuthState::Fresh, AuthState::CodeRequested { .. })
            | (
                AuthState::CodeRequested { .. },
                AuthState::PasswordRequired { .. }
            )
            | (
                AuthState::CodeRequested { .. },
                AuthState::Authorized { .. }
            )
            | (
                AuthState::PasswordRequired { .. },
                AuthState::Authorized { .. }
            )
            | (_, AuthState::Failed { .. })
    );
    if legal {
        Ok(to)
    } else {
        Err(AuthError::WrongState { from, to })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_flood_wait_names() {
        assert_eq!(parse_flood_wait("FLOOD_WAIT_31"), Some(31));
        assert_eq!(parse_flood_wait("FLOOD_PREMIUM_WAIT_7"), Some(7));
        assert_eq!(parse_flood_wait(" FLOOD_WAIT_0 "), Some(0));
        assert_eq!(parse_flood_wait("FLOOD_WAIT_"), None);
        assert_eq!(parse_flood_wait("FLOOD_WAIT_abc"), None);
        assert_eq!(parse_flood_wait("FLOOD_WAIT_-1"), None);
        assert_eq!(parse_flood_wait("PHONE_WAIT_INVALID"), None);
        assert_eq!(parse_flood_wait(""), None);
    }

    #[test]
    fn a_flood_wait_overrides_the_backoff() {
        let policy = FloodPolicy::default();
        // A flood wait of 31 s is used as-is even on the first attempt.
        assert_eq!(policy.delay_for(0, Some(31), 0.0), Duration::from_secs(31));
        // With full randomness the default 20% jitter is added.
        assert_eq!(policy.delay_for(0, Some(31), 1.0), Duration::from_secs(37));
    }

    #[test]
    fn non_flood_failures_back_off_exponentially() {
        let policy = FloodPolicy::new(Duration::from_secs(1), Duration::from_secs(300), 0.0);
        assert_eq!(policy.delay_for(0, None, 0.0), Duration::from_secs(1));
        assert_eq!(policy.delay_for(1, None, 0.0), Duration::from_secs(2));
        assert_eq!(policy.delay_for(2, None, 0.0), Duration::from_secs(4));
        assert_eq!(policy.delay_for(5, None, 0.0), Duration::from_secs(32));
    }

    #[test]
    fn the_delay_is_capped() {
        let policy = FloodPolicy::new(Duration::from_secs(1), Duration::from_secs(10), 0.0);
        assert_eq!(policy.delay_for(9, None, 0.0), Duration::from_secs(10));
        assert_eq!(policy.delay_for(0, Some(999), 0.0), Duration::from_secs(10));
    }

    #[test]
    fn jitter_is_clamped_and_scales_with_randomness() {
        let policy = FloodPolicy::new(Duration::from_secs(10), Duration::from_secs(300), 0.2);
        assert_eq!(policy.delay_for(0, None, 0.0), Duration::from_secs(10));
        assert_eq!(policy.delay_for(0, None, 0.5), Duration::from_secs(11));
        assert_eq!(policy.delay_for(0, None, 1.0), Duration::from_secs(12));
        assert_eq!(policy.delay_for(0, None, 5.0), Duration::from_secs(12));
        let wild = FloodPolicy::new(Duration::from_secs(1), Duration::from_secs(300), 9.0);
        assert_eq!(wild.jitter, 1.0);
    }

    #[test]
    fn giving_up_only_on_a_flood_wait_past_the_cap() {
        let policy = FloodPolicy::new(Duration::from_secs(1), Duration::from_secs(60), 0.0);
        assert!(!policy.should_give_up(None));
        assert!(!policy.should_give_up(Some(60)));
        assert!(policy.should_give_up(Some(61)));
    }

    #[test]
    fn phone_validation() {
        assert!(is_valid_phone("+628123456789"));
        assert!(is_valid_phone("+1234567"));
        assert!(!is_valid_phone("628123456789"));
        assert!(!is_valid_phone("+"));
        assert!(!is_valid_phone("+123456"));
        assert!(!is_valid_phone("+6281234567a"));
        assert!(!is_valid_phone(""));
    }

    #[test]
    fn the_happy_login_path() {
        let first = advance(
            AuthState::Fresh,
            AuthState::CodeRequested {
                phone: "+628123456789".to_string(),
            },
        )
        .unwrap();
        assert_eq!(
            first,
            AuthState::CodeRequested {
                phone: "+628123456789".to_string()
            }
        );
        let second = advance(
            first,
            AuthState::PasswordRequired {
                phone: "+628123456789".to_string(),
            },
        )
        .unwrap();
        let third = advance(second, AuthState::Authorized { user_id: 4242 }).unwrap();
        assert!(third.is_authorized());
        assert!(third.is_terminal());
    }

    #[test]
    fn login_can_skip_the_password() {
        let state = advance(
            AuthState::Fresh,
            AuthState::CodeRequested {
                phone: "+628123456789".to_string(),
            },
        )
        .unwrap();
        let done = advance(state, AuthState::Authorized { user_id: 7 }).unwrap();
        assert!(done.is_authorized());
    }

    #[test]
    fn a_bad_phone_is_rejected() {
        assert_eq!(
            advance(
                AuthState::Fresh,
                AuthState::CodeRequested {
                    phone: "not-a-phone".to_string()
                }
            ),
            Err(AuthError::InvalidPhone)
        );
    }

    #[test]
    fn illegal_transitions_are_rejected() {
        let err = advance(AuthState::Fresh, AuthState::Authorized { user_id: 1 });
        assert!(matches!(err, Err(AuthError::WrongState { .. })));
        assert!(advance(
            AuthState::Fresh,
            AuthState::PasswordRequired {
                phone: "+628123456789".to_string()
            }
        )
        .is_err());
        assert!(advance(
            AuthState::Fresh,
            AuthState::CodeRequested {
                phone: "+628123456789".to_string()
            }
        )
        .is_ok());
    }

    #[test]
    fn a_failed_flow_can_restart_but_authorized_cannot_advance() {
        let failed = AuthState::Failed {
            reason: "bad code".to_string(),
        };
        assert!(failed.is_terminal());
        assert!(advance(
            failed,
            AuthState::CodeRequested {
                phone: "+628123456789".to_string()
            }
        )
        .is_err());
        assert_eq!(
            advance(
                AuthState::Fresh,
                AuthState::Failed {
                    reason: "cancelled".to_string()
                }
            )
            .unwrap(),
            AuthState::Failed {
                reason: "cancelled".to_string()
            }
        );
    }

    #[test]
    fn failed_is_reachable_from_any_active_state() {
        for state in [
            AuthState::Fresh,
            AuthState::CodeRequested {
                phone: "+628123456789".to_string(),
            },
            AuthState::PasswordRequired {
                phone: "+628123456789".to_string(),
            },
        ] {
            assert!(advance(
                state,
                AuthState::Failed {
                    reason: "x".to_string()
                }
            )
            .is_ok());
        }
    }
}
