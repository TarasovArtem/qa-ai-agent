//! OD-06 §5.5: the enrolled root non-overlap invariant against live
//! identities (D-06a part).
//!
//! Implemented here: M1 (live W path, dev, ino, owner and mode), M2 (root
//! strictly beneath W), M3 (one-segment-at-a-time walk from dW with
//! `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_XDEV`, equal mount
//! ID on every directory, R not a mount root), M4 (live R dev/ino equal
//! enrollment, R dev equals W dev), overlap rules 1–3 with live ancestor
//! identities, and the canonical comparison procedure including F1 on the
//! retained descriptors dW and dR.
//!
//! D-04b (WP3-B B7A): [`live_root_identity`] checks the Stage 4
//! root-identity-v1 of the live root reached by the walk, and the procedure
//! applies it to every enrolled root right after M4.
//!
//! Mount IDs are read live and never persisted. Every descriptor produced
//! by the walk is retained in the returned [`RootSet`]; later access is
//! relative to it (no path re-resolution).

#![forbid(unsafe_code)]

use crate::fsx::{open_abs_dir, open_dir_beneath, Meta};
use crate::refusal::{Check, Ineligible, Result};
use crate::storage;
use qa_agent_controller_v1::enrollment::{Enrollment, Workspace};
use qa_agent_controller_v1::grammar;
use qa_agent_controller_v1::request::Root;
use qa_agent_controller_v1::root_identity;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

/// A retained directory descriptor with its live identity.
#[derive(Debug)]
pub struct DirAnchor {
    fd: OwnedFd,
    meta: Meta,
}

impl DirAnchor {
    /// The retained descriptor.
    pub fn fd(&self) -> BorrowedFd<'_> {
        self.fd.as_fd()
    }
    /// Live metadata.
    pub fn meta(&self) -> &Meta {
        &self.meta
    }
}

/// Opens W at `path` by a descriptor walk from `/` with no symlink
/// component, and records its live identity. Applies no policy: M1 is
/// [`m1_verify`].
pub fn observe_workspace(path: &str) -> Result<DirAnchor> {
    let (fd, meta) = open_abs_dir(Check::M1, path)?;
    Ok(DirAnchor { fd, meta })
}

/// M1 policy: live dev and ino equal the enrolled workspace; W is
/// root-owned and not group- or other-writable.
pub fn m1_verify(w: &DirAnchor, enrolled: &Workspace) -> Result<()> {
    if w.meta.dev().to_string() != enrolled.dev || w.meta.ino().to_string() != enrolled.ino {
        return Err(Ineligible::new(Check::M1, "IDENTITY_MISMATCH"));
    }
    if w.meta.uid() != 0 {
        return Err(Ineligible::new(Check::M1, "NOT_ROOT_OWNED"));
    }
    if w.meta.perm() & 0o022 != 0 {
        return Err(Ineligible::new(Check::M1, "WRITABLE"));
    }
    Ok(())
}

/// M1: observe the enrolled workspace path and verify it.
pub fn m1(enrolled: &Workspace) -> Result<DirAnchor> {
    let w = observe_workspace(&enrolled.path)?;
    m1_verify(&w, enrolled)?;
    Ok(w)
}

/// M2: R's canonical path is W + "/" + one or more segments (R != W).
/// Returns the segments of the W-relative walk. W = "/" never qualifies (it
/// is an ancestor of every controller artifact path, which enrollment
/// forbids), and the portable prefix rule does not admit it.
pub fn m2_segments<'a>(w_path: &str, r_path: &'a str) -> Result<Vec<&'a str>> {
    if !grammar::is_canonical_absolute_path(r_path) || r_path == w_path || !grammar::is_at_or_beneath(r_path, w_path) {
        return Err(Ineligible::new(Check::M2, "NOT_BENEATH_WORKSPACE"));
    }
    Ok(r_path[w_path.len() + 1..].split('/').collect())
}

/// A root reached by the M3 walk.
#[derive(Debug)]
pub struct LiveRoot {
    fd: OwnedFd,
    meta: Meta,
    ancestors: Vec<(u64, u64)>,
}

impl LiveRoot {
    /// The retained root descriptor dR.
    pub fn fd(&self) -> BorrowedFd<'_> {
        self.fd.as_fd()
    }
    /// Live metadata of R.
    pub fn meta(&self) -> &Meta {
        &self.meta
    }
    /// Live (dev, ino) of every directory from W down to R's parent.
    pub fn ancestors(&self) -> &[(u64, u64)] {
        &self.ancestors
    }
}

/// M3: walks from `w` one segment at a time with no symlink, no magic link
/// and no mount crossing. Every directory, including R, has W's mount ID,
/// and R is not a mount root.
pub fn m3_walk(w: &DirAnchor, segments: &[&str]) -> Result<LiveRoot> {
    if segments.is_empty() {
        return Err(Ineligible::new(Check::M2, "NOT_BENEATH_WORKSPACE"));
    }
    let mut ancestors = vec![(w.meta.dev(), w.meta.ino())];
    let mut cur: Option<(OwnedFd, Meta)> = None;
    for seg in segments {
        let parent = match &cur {
            Some((fd, _)) => fd.as_fd(),
            None => w.fd(),
        };
        let (fd, m) = open_dir_beneath(Check::M3, parent, seg)?;
        if !m.is_dir() {
            return Err(Ineligible::new(Check::M3, "NOT_DIRECTORY"));
        }
        if m.mnt_id() != w.meta.mnt_id() {
            return Err(Ineligible::new(Check::M3, "MOUNT_ID_DIFFERS"));
        }
        if let Some((_, pm)) = &cur {
            ancestors.push((pm.dev(), pm.ino()));
        }
        cur = Some((fd, m));
    }
    let (fd, meta) = cur.ok_or(Ineligible::new(Check::M3, "NOT_DIRECTORY"))?;
    if meta.is_mount_root() {
        return Err(Ineligible::new(Check::M3, "MOUNT_ROOT"));
    }
    Ok(LiveRoot { fd, meta, ancestors })
}

/// M4: R's live dev/ino equal its enrolled dev/ino, and R's dev equals W's.
pub fn m4(r: &LiveRoot, enrolled: &Root, w: &DirAnchor) -> Result<()> {
    if r.meta.dev().to_string() != enrolled.dev || r.meta.ino().to_string() != enrolled.ino {
        return Err(Ineligible::new(Check::M4, "IDENTITY_MISMATCH"));
    }
    if r.meta.dev() != w.meta.dev() {
        return Err(Ineligible::new(Check::M4, "DEV_DIFFERS"));
    }
    Ok(())
}

/// D-04b (WP3-B B7A): the live Stage 4 root identity of R.
///
/// `walked_path` is the canonical path the §5.5 walk resolved (W + its M2
/// segments, no symlink, no mount crossing), and `claimed` is an enrolled or
/// requested §4.2 root record. Refuses unless:
/// - the claimed path is exactly the walked path (`ROOT_PATH_MISMATCH`);
/// - the claimed dev and ino are exactly R's live dev and ino
///   (`ROOT_DEV_INO_MISMATCH`);
/// - the claimed digest equals the root-identity-v1 digest of the walked path
///   and R's live dev and ino (`ROOT_IDENTITY_MISMATCH`).
///
/// The live values come only from the retained descriptor dR, whose
/// `statx` was accepted with every required field (no fallback). This is a
/// consistency check; it grants no execution authority.
pub fn live_root_identity(r: &LiveRoot, walked_path: &str, claimed: &Root) -> Result<()> {
    const K: Check = Check::RootIdentity;
    if claimed.path != walked_path {
        return Err(Ineligible::new(K, "ROOT_PATH_MISMATCH"));
    }
    let live = Root {
        path: walked_path.to_owned(),
        dev: r.meta.dev().to_string(),
        ino: r.meta.ino().to_string(),
        digest: claimed.digest.clone(),
    };
    if live.dev != claimed.dev || live.ino != claimed.ino {
        return Err(Ineligible::new(K, "ROOT_DEV_INO_MISMATCH"));
    }
    root_identity::verify(&live).map_err(|_| Ineligible::new(K, "ROOT_IDENTITY_MISMATCH"))
}

/// The live facts overlap rules 1–3 compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RootFacts<'a> {
    /// Canonical path bytes.
    pub path: &'a str,
    /// Live dev.
    pub dev: u64,
    /// Live ino.
    pub ino: u64,
    /// Live (dev, ino) of each ancestor directory on the walk.
    pub ancestors: &'a [(u64, u64)],
}

/// Overlap rules 1–3 (§5.5): same canonical path; one path + "/" a byte
/// prefix of the other; or one root's dev/ino equal to the other's dev/ino
/// or to any of its ancestors' dev/ino.
pub fn overlap(a: &RootFacts<'_>, b: &RootFacts<'_>) -> bool {
    let rule12 = grammar::is_at_or_beneath(b.path, a.path) || grammar::is_at_or_beneath(a.path, b.path);
    let rule3 = (a.dev, a.ino) == (b.dev, b.ino)
        || b.ancestors.contains(&(a.dev, a.ino))
        || a.ancestors.contains(&(b.dev, b.ino));
    rule12 || rule3
}

/// The retained descriptors of a successful procedure.
#[derive(Debug)]
pub struct RootSet {
    /// dW.
    pub workspace: DirAnchor,
    /// W's filesystem type (F1).
    pub fs_type: i64,
    /// dR of each enrolled root, in enrollment order, with its canonical path.
    pub roots: Vec<(String, LiveRoot)>,
}

/// The §5.5 canonical comparison procedure: (a) M1, retaining dW, then F1(W)
/// on dW; (b) M2–M4 for each root, retaining dR, then F1(R) on dR; (c)
/// overlap rules 1–3 pairwise on canonical paths and live identities. Any
/// failure refuses (a persisted violation fails runner qualification closed).
pub fn root_procedure(e: &Enrollment) -> Result<RootSet> {
    let w = m1(&e.workspace)?;
    let fs_type = storage::f1(w.fd(), &[])?;
    let mut roots = Vec::with_capacity(e.roots.len());
    for r in &e.roots {
        let segs = m2_segments(&e.workspace.path, &r.root.path)?;
        let live = m3_walk(&w, &segs)?;
        m4(&live, &r.root, &w)?;
        live_root_identity(&live, &r.root.path, &r.root)?;
        storage::f1(w.fd(), &[live.fd()])?;
        roots.push((r.root.path.clone(), live));
    }
    for i in 0..roots.len() {
        for j in i + 1..roots.len() {
            let fa = facts(&roots[i]);
            let fb = facts(&roots[j]);
            if overlap(&fa, &fb) {
                return Err(Ineligible::new(Check::Overlap, "ROOTS_OVERLAP"));
            }
        }
    }
    Ok(RootSet { workspace: w, fs_type, roots })
}

fn facts(r: &(String, LiveRoot)) -> RootFacts<'_> {
    RootFacts { path: &r.0, dev: r.1.meta.dev(), ino: r.1.meta.ino(), ancestors: &r.1.ancestors }
}
