//! What the user chose about updates.

use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Updates {
    /// Look for a newer release when the app starts. This is the only thing
    /// the app asks the network for, and it sends nothing but its version.
    pub check: bool,
    /// The version whose notice the user sent away with "Later"; it is not
    /// shown again, and the next release is. Empty when there is none.
    pub dismissed: String,
}

impl Default for Updates {
    fn default() -> Self {
        Self {
            check: true,
            dismissed: String::new(),
        }
    }
}
