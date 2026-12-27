//! Shared tool visibility, replay and concurrency metadata.

/// What a runtime may advertise. Named fields, not positional booleans, so a
/// new capability cannot be passed in the wrong slot.
#[derive(Clone, Copy, Debug, Default)]
pub struct Capabilities {
    pub read: bool,
    pub write: bool,
    pub read_write: bool,
    pub shell: bool,
}

/// What one tool needs. Shell variants classify the model-visible interpreter;
/// `Capabilities::shell` grants only coarse shell authority. The exact prepared
/// interpreter identity (`bash`, `pwsh`, `powershell`) is the visibility gate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    Read,
    Write,
    ReadAndWrite,
    ReadWrite,
    ShellUnix,
    ShellWindows,
    Job,
    JobInput,
}

/// One row per advertised tool: the single place that records capability,
/// transport replay sensitivity and whether it may run concurrently. Visibility,
/// exactly-once tunnel admission, the concurrency gate, `--list-tools` and log
/// labels all read this table.
pub struct ToolSpec {
    pub name: &'static str,
    pub capability: Capability,
    /// Whether one authenticated tunnel request identity must execute this tool
    /// at most once. This belongs beside the tool definition so a future
    /// side-effecting tool cannot silently miss transport replay protection.
    pub request_replay: bool,
    /// Pure reads that may overlap each other without an operation gate. Read
    /// only on platforms that still serialize mutation.
    #[cfg_attr(target_os = "linux", allow(dead_code))]
    pub concurrent_read: bool,
}

pub const TOOL_SPECS: &[ToolSpec] = &[
    ToolSpec {
        name: "ls",
        capability: Capability::Read,
        request_replay: false,
        concurrent_read: true,
    },
    ToolSpec {
        name: "find",
        capability: Capability::Read,
        request_replay: false,
        concurrent_read: true,
    },
    ToolSpec {
        name: "grep",
        capability: Capability::Read,
        request_replay: false,
        concurrent_read: true,
    },
    ToolSpec {
        name: "read",
        capability: Capability::Read,
        request_replay: false,
        concurrent_read: true,
    },
    ToolSpec {
        name: "bread",
        capability: Capability::Read,
        request_replay: false,
        concurrent_read: true,
    },
    ToolSpec {
        name: "write",
        capability: Capability::Write,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "bwrite",
        capability: Capability::Write,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "cp",
        capability: Capability::ReadAndWrite,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "mv",
        capability: Capability::Write,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "rm",
        capability: Capability::Write,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "edit",
        capability: Capability::ReadWrite,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "patch",
        capability: Capability::ReadWrite,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "bedit",
        capability: Capability::ReadWrite,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "bash",
        capability: Capability::ShellUnix,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "pwsh",
        capability: Capability::ShellWindows,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "powershell",
        capability: Capability::ShellWindows,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "batch",
        capability: Capability::Job,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "jobs_list",
        capability: Capability::Job,
        request_replay: false,
        concurrent_read: true,
    },
    ToolSpec {
        name: "jobs_get",
        capability: Capability::Job,
        request_replay: false,
        concurrent_read: true,
    },
    ToolSpec {
        name: "jobs_read",
        capability: Capability::Job,
        request_replay: false,
        concurrent_read: true,
    },
    ToolSpec {
        name: "jobs_ack",
        capability: Capability::Job,
        request_replay: false,
        concurrent_read: false,
    },
    ToolSpec {
        name: "jobs_send",
        capability: Capability::JobInput,
        request_replay: true,
        concurrent_read: false,
    },
    ToolSpec {
        name: "jobs_cancel",
        capability: Capability::Job,
        request_replay: true,
        concurrent_read: false,
    },
];

/// Whether a `tools/call` must be executed at most once for one authenticated
/// tunnel request identity. Keep this derived from the same capability table
/// that owns the tool surface so transport replay policy cannot drift into a
/// separate name list.
pub(crate) fn tool_requires_request_replay(name: &str) -> bool {
    TOOL_SPECS
        .iter()
        .find(|spec| spec.name == name)
        .is_some_and(|spec| spec.request_replay)
}

impl Capabilities {
    pub fn allows(self, capability: Capability) -> bool {
        match capability {
            Capability::Read => self.read,
            Capability::Write => self.write,
            Capability::ReadAndWrite => self.read && self.write,
            Capability::ReadWrite => self.read_write,
            Capability::ShellUnix | Capability::ShellWindows => self.shell,
            Capability::Job => self.shell || self.read || self.write || self.read_write,
            Capability::JobInput => self.shell,
        }
    }
}
