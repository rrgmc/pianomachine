//! Everywhere but Windows: no COM apartment to join.

pub(super) struct Mta;

impl Mta {
    pub(super) fn enter() -> Self {
        Self
    }
}
