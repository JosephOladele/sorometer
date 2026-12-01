//! Loads a sorometer scenario and runs it against real contract WASM in the
//! Soroban host, measuring what every call costs.
//!
//! ```no_run
//! let scenario = sorometer_core::Scenario::load("sorometer.toml".as_ref()).unwrap();
//! let report = sorometer_core::run(&scenario).unwrap();
//! println!("{} calls measured", report.measurements.len());
//! ```

pub mod args;
pub mod runner;
pub mod scenario;

pub use args::{parse_arg, Arg, ArgError};
pub use runner::{mainnet_limits, run, RunError};
pub use scenario::{Call, ContractSpec, Expect, LedgerSpec, Scenario, ScenarioError, TokenSpec};
