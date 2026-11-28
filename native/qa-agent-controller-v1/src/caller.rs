//! Amendment A3.2 caller observation model (B5-01) and authentication
//! policy consistency checks (B5-02). Data only.
//!
//! [`check_caller`] compares a synthetic [`CallerObservation`] with the
//! enrolled caller (the existing B1 [`Caller`] model, B5-04) in A3.2 order:
//! 1. euid = ruid = 0 and argv is empty;
//! 2. fd 0 and fd 1 are each a socket of domain AF_UNIX and type
//!    SOCK_STREAM;
//! 3. the peer credentials of fd 0 and fd 1 name the same pid, which is
//!    greater than 1, and uid/gid equal the enrolled caller;
//! 4. the pidfd of the fd 0 peer refers to a live process whose real and
//!    effective uid equal the enrolled uid;
//! 5. the invocation environment (the three variables A3.2 item 5 names)
//!    is present and equals the enrolled caller, as a cross-check only;
//! 6. the effective invocation policy is qualified (A3.3).
//!
//! The first failing condition refuses. A3.2 maps every failure to
//! REFUSED/CALLER_REFUSED (exit 5); the mapping of these internal codes to
//! public reasons belongs to WP4 (D-12). A missing observation refuses as
//! `CALLER_OBSERVATION_MISSING`; it is never treated as a pass.
//!
//! Nothing here reads a socket, a pidfd, the environment or any policy file,
//! and a pass is not authentication: kernel-backed observation and the
//! C1a/R1a placement remain the D-02 runtime part (WP4).

#![forbid(unsafe_code)]

use crate::enrollment::Caller;
use crate::error::{Error, ErrorKind, Result};
use crate::observation::{Provenance, SyntheticConsistency};

const K: ErrorKind = ErrorKind::Caller;

const fn err(code: &'static str) -> Error {
    Error::new(K, code)
}

const MISSING: Error = err("CALLER_OBSERVATION_MISSING");

/// File type class of fd 0 or fd 1 (`S_IF*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FdType {
    /// `S_IFSOCK`
    Socket,
    /// `S_IFIFO` (a pipe)
    Fifo,
    /// `S_IFREG`
    Regular,
    /// `S_IFCHR` (for example a tty, a pty or `/dev/null`)
    CharDevice,
    /// `S_IFBLK`
    BlockDevice,
    /// `S_IFDIR`
    Directory,
    /// `S_IFLNK`
    Symlink,
}

/// Socket domain (`SO_DOMAIN`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketDomain {
    /// `AF_UNIX`
    Unix,
    /// `AF_INET`
    Inet,
    /// `AF_INET6`
    Inet6,
    /// Any other domain.
    Other,
}

/// Socket type (`SO_TYPE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketType {
    /// `SOCK_STREAM`
    Stream,
    /// `SOCK_DGRAM`
    Datagram,
    /// `SOCK_SEQPACKET`
    SeqPacket,
    /// Any other type.
    Other,
}

/// Peer credentials of a socket (`SO_PEERCRED`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerCred {
    /// Peer pid (signed, as the kernel structure carries it).
    pub pid: i64,
    /// Peer uid.
    pub uid: u32,
    /// Peer gid.
    pub gid: u32,
}

/// Observation of one standard stream descriptor (fd 0 or fd 1).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FdObservation {
    /// File type class.
    pub fd_type: Option<FdType>,
    /// `SO_DOMAIN`, for a socket.
    pub domain: Option<SocketDomain>,
    /// `SO_TYPE`, for a socket.
    pub socket_type: Option<SocketType>,
    /// `SO_PEERCRED`, for a connected socket.
    pub peer_cred: Option<PeerCred>,
}

/// Observation of the fd 0 peer's pidfd (`SO_PEERPIDFD`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PidfdObservation {
    /// The process the pidfd refers to is still alive.
    pub alive: bool,
    /// Its real uid.
    pub ruid: u32,
    /// Its effective uid.
    pub euid: u32,
}

/// The three invocation-environment values A3.2 item 5 names (the
/// privilege helper's uid, gid and user variables). `None` means the
/// variable was absent.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InvocationEnv {
    /// The uid variable.
    pub uid: Option<String>,
    /// The gid variable.
    pub gid: Option<String>,
    /// The user variable.
    pub user: Option<String>,
}

/// One synthetic observation of everything A3.2 inspects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallerObservation {
    /// Always [`Provenance::Synthetic`] in this crate.
    pub provenance: Provenance,
    /// Effective uid of the broker process.
    pub euid: Option<u32>,
    /// Real uid of the broker process.
    pub ruid: Option<u32>,
    /// Number of arguments after the program name.
    pub argv_len: Option<usize>,
    /// fd 0.
    pub fd0: FdObservation,
    /// fd 1.
    pub fd1: FdObservation,
    /// The pidfd obtained from fd 0.
    pub pidfd: Option<PidfdObservation>,
    /// The item 5 cross-check values.
    pub env: InvocationEnv,
    /// Whether the effective invocation policy is the qualified one (A3.3).
    /// Established only by qualification, never by this crate.
    pub policy_qualified: Option<bool>,
}

/// Item 2 for one descriptor; returns its peer credentials for item 3.
fn unix_stream_peer(fd: &FdObservation) -> Result<PeerCred> {
    if fd.fd_type.ok_or(MISSING)? != FdType::Socket {
        return Err(err("CALLER_FD_NOT_SOCKET"));
    }
    if fd.domain.ok_or(MISSING)? != SocketDomain::Unix || fd.socket_type.ok_or(MISSING)? != SocketType::Stream {
        return Err(err("CALLER_FD_NOT_UNIX_STREAM"));
    }
    fd.peer_cred.ok_or(MISSING)
}

fn env_equals(value: &Option<String>, expected: &str) -> Result<()> {
    match value {
        None => Err(err("CALLER_ENV_ABSENT")),
        Some(v) if v == expected => Ok(()),
        Some(_) => Err(err("CALLER_ENV_MISMATCH")),
    }
}

/// A3.2 items 1–6 over a synthetic observation and the enrolled caller, in
/// order. A pass is [`SyntheticConsistency`], never authentication.
pub fn check_caller(obs: &CallerObservation, caller: &Caller) -> Result<SyntheticConsistency> {
    match obs.provenance {
        Provenance::Synthetic => {}
    }
    // Item 1.
    if obs.euid.ok_or(MISSING)? != 0 || obs.ruid.ok_or(MISSING)? != 0 {
        return Err(err("CALLER_NOT_ROOT"));
    }
    if obs.argv_len.ok_or(MISSING)? != 0 {
        return Err(err("CALLER_ARGV"));
    }
    // Item 2.
    let p0 = unix_stream_peer(&obs.fd0)?;
    let p1 = unix_stream_peer(&obs.fd1)?;
    // Item 3.
    if p0.pid != p1.pid {
        return Err(err("CALLER_PEER_MISMATCH"));
    }
    if p0.pid <= 1 {
        return Err(err("CALLER_PEER_PID"));
    }
    if [p0, p1].iter().any(|p| p.uid != caller.uid || p.gid != caller.gid) {
        return Err(err("CALLER_PEER_IDENTITY"));
    }
    // Item 4.
    let pidfd = obs.pidfd.ok_or(MISSING)?;
    if !pidfd.alive {
        return Err(err("CALLER_PIDFD_DEAD"));
    }
    if pidfd.ruid != caller.uid || pidfd.euid != caller.uid {
        return Err(err("CALLER_PIDFD_IDENTITY"));
    }
    // Item 5 (consistency cross-check only; never sufficient on its own).
    env_equals(&obs.env.uid, &caller.uid.to_string())?;
    env_equals(&obs.env.gid, &caller.gid.to_string())?;
    env_equals(&obs.env.user, &caller.account)?;
    // Item 6.
    if !obs.policy_qualified.ok_or(MISSING)? {
        return Err(err("CALLER_POLICY_UNQUALIFIED"));
    }
    Ok(SyntheticConsistency::new())
}
