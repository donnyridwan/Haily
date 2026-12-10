//! Server clock. Attendance always uses this, never the phone's clock.
//! Tests swap in a manual clock to check day boundaries and lateness.

use std::sync::{Arc, Mutex};
use time::OffsetDateTime;

#[derive(Clone, Default)]
pub struct Clock {
    manual: Option<Arc<Mutex<OffsetDateTime>>>,
}

impl Clock {
    pub fn system() -> Self {
        Self { manual: None }
    }

    /// A clock that only moves when [`Clock::set`] is called.
    pub fn manual(at: OffsetDateTime) -> Self {
        Self {
            manual: Some(Arc::new(Mutex::new(at))),
        }
    }

    pub fn set(&self, at: OffsetDateTime) {
        if let Some(m) = &self.manual {
            *m.lock().expect("clock lock") = at;
        }
    }

    pub fn now(&self) -> OffsetDateTime {
        match &self.manual {
            Some(m) => *m.lock().expect("clock lock"),
            None => OffsetDateTime::now_utc(),
        }
    }
}
