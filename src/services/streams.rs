//! The blockchain streams the application publishes to, with the labels shown in the interface.

use serde_json::{Map, Value};

/// The stream that holds the raw file content.
pub const FILE_DATA: &str = "file.data";
/// The stream that holds the file metadata.
pub const FILE_METADATA: &str = "file.metadata";
/// The stream that holds the chunks of large files.
pub const FILE_CHUNKS: &str = "file.chunks";

pub(crate) const LEGACY_FILE_METADATA: &str = "File.metadata";

// MultiChain resolves file stream names without regard to case, but lists the original spelling.
pub fn canonical_name(id: &str) -> &str {
    [FILE_DATA, FILE_METADATA, FILE_CHUNKS]
        .into_iter()
        .find(|name| name.eq_ignore_ascii_case(id))
        .unwrap_or(id)
}

/// The group a stream belongs to, used to decide where it shows up in the interface.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StreamGroup {
    Procurement,
    File,
    User,
    Integrity,
    Audit,
    Config,
}

/// A stream on the chain, with the name and purpose shown to the user.
pub struct Stream {
    pub id: &'static str,
    pub display_name: &'static str,
    pub description: &'static str,
    pub group: StreamGroup,
}

/// Every stream the application publishes to.
pub const STREAMS: &[Stream] = &[
    Stream {
        id: "procurement.metadata",
        display_name: "Procurement Metadata",
        description: "Stores core procurement metadata and details",
        group: StreamGroup::Procurement,
    },
    Stream {
        id: "procurement.documents",
        display_name: "Procurement Documents",
        description: "Stores procurement documents and their metadata",
        group: StreamGroup::Procurement,
    },
    Stream {
        id: "procurement.status",
        display_name: "Procurement Status",
        description: "Tracks status changes throughout the procurement process",
        group: StreamGroup::Procurement,
    },
    Stream {
        id: "procurement.events",
        display_name: "Procurement Events",
        description: "Records procurement events and activities",
        group: StreamGroup::Procurement,
    },
    Stream {
        id: "procurement.corrections",
        display_name: "Procurement Corrections",
        description: "Maintains correction records and amendments",
        group: StreamGroup::Procurement,
    },
    Stream {
        id: "procurement.metadata.corrections",
        display_name: "Procurement Metadata Corrections",
        description: "Maintains corrections to procurement metadata",
        group: StreamGroup::Procurement,
    },
    Stream {
        id: "procurement.archive",
        display_name: "Procurement Archive",
        description: "Tracks archived status of procurements",
        group: StreamGroup::Procurement,
    },
    Stream {
        id: FILE_DATA,
        display_name: "File Data",
        description: "Stores raw file data and binary content",
        group: StreamGroup::File,
    },
    Stream {
        id: FILE_METADATA,
        display_name: "File Metadata",
        description: "Stores file metadata, hashes, and storage information",
        group: StreamGroup::File,
    },
    Stream {
        id: FILE_CHUNKS,
        display_name: "File Chunks",
        description: "Stores chunked file data for large files",
        group: StreamGroup::File,
    },
    Stream {
        id: "user.registrations",
        display_name: "User Registrations",
        description: "Records user registration events on the blockchain",
        group: StreamGroup::User,
    },
    Stream {
        id: "integrity.violations",
        display_name: "Integrity Violations",
        description: "Permanent append-only audit trail of all integrity violations and recovery operations",
        group: StreamGroup::Integrity,
    },
    Stream {
        id: "audit.trail",
        display_name: "Audit Trail",
        description: "Immutable record of all user actions (create, update, delete) for accountability",
        group: StreamGroup::Audit,
    },
    Stream {
        id: "document.access",
        display_name: "Document Access",
        description: "Immutable record of who accessed which documents and when",
        group: StreamGroup::Audit,
    },
    Stream {
        id: "config.workflows",
        display_name: "Workflow Configurations",
        description: "Immutable record of workflow configuration changes",
        group: StreamGroup::Config,
    },
    Stream {
        id: "config.stage_docs",
        display_name: "Stage Document Configurations",
        description: "Immutable record of stage document requirement changes",
        group: StreamGroup::Config,
    },
    Stream {
        id: "user.login_sessions",
        display_name: "User Login Sessions",
        description: "Immutable record of user login and logout events for forensics",
        group: StreamGroup::Audit,
    },
];

/// The stream with the given identifier.
pub fn find(id: &str) -> Option<&'static Stream> {
    STREAMS.iter().find(|stream| stream.id == canonical_name(id))
}

/// The name shown for a stream, or the identifier itself when the stream is unknown.
pub fn display_name(id: &str) -> &str {
    find(id).map(|stream| stream.display_name).unwrap_or(id)
}

/// The streams that hold procurement records.
pub fn procurement_streams() -> impl Iterator<Item = &'static Stream> {
    STREAMS.iter().filter(|stream| stream.group == StreamGroup::Procurement)
}

/// Every stream identifier with its display name, ready to be sent to the interface.
pub fn display_names() -> Map<String, Value> {
    STREAMS
        .iter()
        .map(|stream| (stream.id.to_owned(), Value::from(stream.display_name)))
        .collect()
}
