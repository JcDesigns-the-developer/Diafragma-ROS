//! Native virtual filesystem namespace.
//!
//! The first backend is the existing page-backed RAM filesystem. This module
//! adds canonical absolute paths and a mount table without pretending the
//! current backend supports directories or persistent storage. Until directory
//! nodes exist, RAMFS mounts expose files only at the mount root.

use crate::ramfs;
use crate::sync::SpinLock;

pub const MAX_PATH: usize = 256;
pub const MAX_COMPONENTS: usize = 32;
pub const MAX_MOUNTS: usize = 8;
const MAX_MOUNT_PATH: usize = 64;

#[derive(Copy, Clone)]
pub struct CanonicalPath {
    bytes: [u8; MAX_PATH],
    len: usize,
}

impl CanonicalPath {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_root(&self) -> bool {
        self.len == 1 && self.bytes[0] == b'/'
    }
}

#[derive(Copy, Clone)]
struct Mount {
    used: bool,
    path: [u8; MAX_MOUNT_PATH],
    path_len: usize,
}

impl Mount {
    const EMPTY: Self = Self {
        used: false,
        path: [0; MAX_MOUNT_PATH],
        path_len: 0,
    };
}

struct MountTable {
    mounts: [Mount; MAX_MOUNTS],
    count: usize,
}

impl MountTable {
    const fn new() -> Self {
        Self {
            mounts: [Mount::EMPTY; MAX_MOUNTS],
            count: 0,
        }
    }
}

static MOUNTS: SpinLock<MountTable> = SpinLock::new(MountTable::new());

/// Normalize an absolute or root-relative path.
///
/// Repeated separators and "." components are removed. ".." removes one
/// preceding component but never escapes the root. Empty paths resolve to "/".
pub fn canonicalize(path: &[u8]) -> Option<CanonicalPath> {
    if path.len() >= MAX_PATH {
        return None;
    }

    let mut result = CanonicalPath {
        bytes: [0; MAX_PATH],
        len: 1,
    };
    result.bytes[0] = b'/';

    let mut component_starts = [0usize; MAX_COMPONENTS];
    let mut component_count = 0usize;
    let mut cursor = 0usize;

    while cursor < path.len() {
        while cursor < path.len() && path[cursor] == b'/' {
            cursor += 1;
        }
        if cursor >= path.len() {
            break;
        }

        let start = cursor;
        while cursor < path.len() && path[cursor] != b'/' {
            let byte = path[cursor];
            if byte == 0 || byte < 0x20 || byte == 0x7F {
                return None;
            }
            cursor += 1;
        }

        let component = &path[start..cursor];
        if component == b"." {
            continue;
        }
        if component == b".." {
            if component_count != 0 {
                component_count -= 1;
                result.len = component_starts[component_count];
            }
            continue;
        }

        if component_count >= MAX_COMPONENTS {
            return None;
        }

        component_starts[component_count] = result.len;
        component_count += 1;

        let separator: usize = if result.len > 1 { 1 } else { 0 };
        let required = separator.checked_add(component.len())?;
        if result.len.checked_add(required)? >= MAX_PATH {
            return None;
        }

        if separator != 0 {
            result.bytes[result.len] = b'/';
            result.len += 1;
        }

        result.bytes[result.len..result.len + component.len()]
            .copy_from_slice(component);
        result.len += component.len();
    }

    Some(result)
}

/// Mount the RAM filesystem at an absolute or root-relative path.
pub fn mount_ramfs(path: &[u8]) -> bool {
    let Some(canonical) = canonicalize(path) else {
        return false;
    };
    let mount_path = canonical.as_bytes();
    if mount_path.len() > MAX_MOUNT_PATH {
        return false;
    }

    let mut table = MOUNTS.lock();
    if table.mounts.iter().any(|mount| {
        mount.used
            && mount.path_len == mount_path.len()
            && &mount.path[..mount.path_len] == mount_path
    }) {
        return false;
    }

    let Some(slot) = table.mounts.iter_mut().find(|mount| !mount.used) else {
        return false;
    };

    slot.path[..mount_path.len()].copy_from_slice(mount_path);
    slot.path_len = mount_path.len();
    slot.used = true;
    table.count += 1;
    true
}

/// Remove a RAMFS mount. The root mount cannot be removed.
pub fn unmount(path: &[u8]) -> bool {
    let Some(canonical) = canonicalize(path) else {
        return false;
    };
    if canonical.is_root() {
        return false;
    }

    let mount_path = canonical.as_bytes();
    let mut table = MOUNTS.lock();
    let Some(slot) = table.mounts.iter_mut().find(|mount| {
        mount.used
            && mount.path_len == mount_path.len()
            && &mount.path[..mount.path_len] == mount_path
    }) else {
        return false;
    };

    *slot = Mount::EMPTY;
    table.count = table.count.saturating_sub(1);
    true
}

fn resolve_ramfs(path: &[u8]) -> Option<([u8; MAX_PATH], usize)> {
    let canonical = canonicalize(path)?;
    let normalized = canonical.as_bytes();
    let table = MOUNTS.lock();

    let mut best: Option<&Mount> = None;
    for mount in table.mounts.iter().filter(|mount| mount.used) {
        if mount.path_len > normalized.len()
            || &normalized[..mount.path_len] != &mount.path[..mount.path_len]
        {
            continue;
        }

        let boundary_ok = mount.path_len == 1
            || normalized.len() == mount.path_len
            || normalized[mount.path_len] == b'/';

        if boundary_ok && best.map_or(true, |current| mount.path_len > current.path_len) {
            best = Some(mount);
        }
    }

    let mount = best?;
    let mut offset = mount.path_len;
    if mount.path_len == 1 {
        offset = 1;
    } else if offset < normalized.len() && normalized[offset] == b'/' {
        offset += 1;
    }

    let relative = &normalized[offset..];
    // The current RAMFS backend is flat. Reject nested paths instead of
    // silently treating directory separators as part of a filename.
    if relative.is_empty() || relative.contains(&b'/') {
        return None;
    }

    let mut name = [0u8; MAX_PATH];
    name[..relative.len()].copy_from_slice(relative);
    Some((name, relative.len()))
}

/// Open a file through the mounted VFS namespace.
pub fn open(path: &[u8]) -> u64 {
    let Some((name, len)) = resolve_ramfs(path) else {
        return u64::MAX;
    };
    ramfs::open(&name[..len])
}

/// Create a file through the mounted VFS namespace.
pub fn create(path: &[u8]) -> u64 {
    let Some((name, len)) = resolve_ramfs(path) else {
        return u64::MAX;
    };
    ramfs::create(&name[..len])
}

/// Unlink a file through the mounted VFS namespace.
pub fn unlink(path: &[u8]) -> u64 {
    let Some((name, len)) = resolve_ramfs(path) else {
        return u64::MAX;
    };
    ramfs::unlink(&name[..len])
}

/// Initialize the namespace with the RAM filesystem mounted at root.
pub fn init() -> bool {
    mount_ramfs(b"/")
}

/// Return the number of active mounts.
pub fn mount_count() -> usize {
    MOUNTS.lock().count
}


/// Exercise canonicalization rules without touching filesystem contents.
pub fn self_test() -> bool {
    let first = canonicalize(b"//apps/../test.txt");
    let second = canonicalize(b"foo//./bar/../baz");
    let root = canonicalize(b"/../../");
    let invalid = canonicalize(b"/bad\x01path");

    matches!(first, Some(path) if path.as_bytes() == b"/test.txt")
        && matches!(second, Some(path) if path.as_bytes() == b"/foo/baz")
        && matches!(root, Some(path) if path.is_root())
        && invalid.is_none()
}
