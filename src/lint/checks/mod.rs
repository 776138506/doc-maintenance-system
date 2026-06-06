pub mod canonical;
pub mod cross_ref;
pub mod file_exists;
pub mod last_commit;
pub mod level_valid;
pub mod naming;
pub mod orphan_doc;
pub mod orphan_file;
pub mod state_valid;
pub mod type_valid;

// re-export 父模块的关键类型，让子模块能用 `use super::{Check, ...}`
pub use super::{Check, CheckCategory, CheckResult, Severity, Violation};
