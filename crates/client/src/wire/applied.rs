//! `AppliedFields`/`AppliedWire` - selection marker and decode
//! shape for the `Applied` object.

use cynic::QueryFragment;
use serde::Deserialize;

use crate::Applied;
use crate::ClientError;
use crate::wire::ThemeEventFields;
use crate::wire::ThemeEventWire;
use crate::wire::ThemeSnapshotFields;
use crate::wire::ThemeSnapshotWire;

/// The `Applied` selection.
#[allow(dead_code)]
#[derive(QueryFragment)]
#[cynic(
    graphql_type = "Applied",
    schema_path = "../graphql/schema.graphql",
    schema_module = "theme_manager_model::schema"
)]
pub(crate) struct AppliedFields {
    /// `event` field.
    event: Option<ThemeEventFields>,
    /// `snapshot` field.
    snapshot: ThemeSnapshotFields,
}

/// The `Applied` object in its wire shape.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AppliedWire {
    /// The event that confirmed the command, if it emitted one.
    pub event: Option<ThemeEventWire>,
    /// The snapshot published after the command applied.
    pub snapshot: ThemeSnapshotWire,
}

impl TryFrom<AppliedWire> for Applied {
    type Error = ClientError;

    fn try_from(wire: AppliedWire) -> Result<Self, ClientError> {
        Ok(Applied {
            event: wire.event.map(TryInto::try_into).transpose()?,
            snapshot: wire.snapshot.into(),
        })
    }
}
