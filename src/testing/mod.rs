//! Test doubles, available with the `testing` feature.
//!
//! [`FakeRdw`] is a drop-in [`Rdw`](crate::Rdw) for application tests. It runs
//! the real query builder and hydrator against seeded rows, so no HTTP is made.
//!
//! ```toml
//! [dev-dependencies]
//! rdw-opendata = { version = "0.1", features = ["testing"] }
//! ```

mod fake_clock;
mod fake_rdw;
mod fake_transport;

pub use fake_clock::FakeClock;
pub use fake_rdw::FakeRdw;
pub use fake_transport::{FakeTransport, RecordedRequest};
