//! `JsonValue` - the `JSON` scalar's marker type for cynic field
//! positions; `serde_json::Value` itself cannot carry the `Scalar`
//! impl (orphan rule).

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use theme_manager_model::schema;

/// Marker newtype carrying the `JSON` scalar in `QueryFragment`
/// selections - the wire types decode the actual values as
/// `serde_json::Value`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct JsonValue(pub Value);

cynic::impl_scalar!(JsonValue, schema::JSON);
