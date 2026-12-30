use serde::{Deserialize, Serialize};

use crate::{Request, Sample};

/// A message sent from an application to a controller.
///
/// The untagged representation preserves the existing newline-delimited JSON format.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum ClientMessage {
    // Samples must be checked first: request fields are a subset of every sample's fields.
    Sample(Sample),
    Request(Request),
}
