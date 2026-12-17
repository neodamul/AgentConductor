//! DD-68: on-demand read-only goal sources; no resident MCP daemon.
mod config;
mod coordinator;
mod http;
mod imports;
mod jsonc;
mod progress;
mod read_calls;
mod routing;
mod schema;
mod selection;
mod sources;
mod transport;
mod worker;
pub use config::{Binding, Server, Settings};
pub use imports::{
    Applied, Preview, Record, Reference, applied, apply, context, discover, preview, receipt_for,
    references,
};
pub use worker::worker_off;
pub const MAX_RESPONSE: usize = 8 * 1024 * 1024;
pub const MAX_SOURCE: usize = 4 * 1024 * 1024;
pub const MAX_ARTIFACT: usize = 64 * 1024 * 1024;
pub use progress::Progress;
pub use routing::{coordinator_profile, preview_with_coordinator, preview_with_progress};
pub use sources::Summary;
pub const MAX_CONTEXT: usize = 48 * 1024;
pub use imports::{load, store};
