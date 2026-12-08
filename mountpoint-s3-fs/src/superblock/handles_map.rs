use crate::metablock::INodeNo;
use crate::sync::Mutex;
use fuser::FileHandle;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

use super::InodeLockedForWriting;

/// Tracks currently open readers and writers (file handles) for inodes, and whether they are active
/// or have been deactivated (done when `flush` is called on the handle).
///
/// Ensures that the inodes are locked for writing while performing any operation.
#[derive(Debug, Default)]
pub struct InodeHandleMap {
    handles: Mutex<HashMap<INodeNo, InodeHandles>>,
}

#[derive(Debug, Default)]
struct InodeHandles {
    readers: HashMap<FileHandle, HandleState>,
    writer: Option<(FileHandle, HandleState)>,
}

#[derive(Debug, PartialEq, Eq)]
enum HandleState {
    Active,
    Inactive,
}

impl InodeHandles {
    fn is_empty(&self) -> bool {
        self.readers.is_empty() && self.writer.is_none()
    }
}

impl InodeHandleMap {
    /// Add a new active reader.
    ///
    /// Will fail if there is an active writer.
    pub fn try_add_reader(&self, locked_inode: &InodeLockedForWriting<'_>, fh: FileHandle) -> bool {
        let mut handles = self.handles.lock().unwrap();
        let entry = handles.entry(locked_inode.ino).or_default();
        if entry
            .writer
            .as_ref()
            .is_some_and(|(_, state)| *state == HandleState::Active)
        {
            return false;
        }
        entry.writer = None;
        entry.readers.insert(fh, HandleState::Active);
        true
    }

    /// Set an existing reader to inactive.
    ///
    /// This is a no-op if the reader is already marked inactive or does not exist in the map.
    pub fn deactivate_reader(&self, locked_inode: &InodeLockedForWriting<'_>, fh: FileHandle) {
        let mut handles = self.handles.lock().unwrap();
        if let Some(entry) = handles.get_mut(&locked_inode.ino)
            && let Some(reader) = entry.readers.get_mut(&fh)
        {
            *reader = HandleState::Inactive;
        }
    }

    /// Set an existing reader to active.
    ///
    /// Return `false` if the reader does not exist.
    pub fn try_activate_reader(&self, locked_inode: &InodeLockedForWriting<'_>, fh: FileHandle) -> bool {
        let mut handles = self.handles.lock().unwrap();
        if let Some(entry) = handles.get_mut(&locked_inode.ino)
            && let Some(reader) = entry.readers.get_mut(&fh)
        {
            *reader = HandleState::Active;
            return true;
        }
        false
    }

    /// Remove an existing reader.
    pub fn remove_reader(&self, locked_inode: &InodeLockedForWriting<'_>, fh: FileHandle) {
        let mut handles = self.handles.lock().unwrap();
        if let Entry::Occupied(mut entry) = handles.entry(locked_inode.ino) {
            entry.get_mut().readers.remove(&fh);
            if entry.get().is_empty() {
                entry.remove();
            }
        }
    }

    /// Set the current writer and removes inactive readers and writer.
    ///
    ///  Will fail if there is another active writer or any active readers.
    pub fn set_writer(&self, locked_inode: &InodeLockedForWriting<'_>, fh: FileHandle) -> Result<(), SetWriterError> {
        let mut handles = self.handles.lock().unwrap();
        let entry = handles.entry(locked_inode.ino).or_default();
        if entry.readers.iter().any(|(_, state)| *state == HandleState::Active) {
            return Err(SetWriterError::ActiveReaders);
        }
        if entry
            .writer
            .as_ref()
            .is_some_and(|(_, state)| *state == HandleState::Active)
        {
            return Err(SetWriterError::ActiveWriter);
        }
        entry.writer = Some((fh, HandleState::Active));
        entry.readers.clear();
        Ok(())
    }

    /// Set the current writer to active.
    ///
    /// Return `false` if `fh` is not the current writer.
    pub fn try_activate_writer(&self, locked_inode: &InodeLockedForWriting<'_>, fh: FileHandle) -> bool {
        let mut handles = self.handles.lock().unwrap();
        if let Some(entry) = handles.get_mut(&locked_inode.ino)
            && let Some((writer, state)) = &mut entry.writer
            && fh == *writer
        {
            *state = HandleState::Active;
            return true;
        }
        false
    }

    /// Set the current writer to inactive.
    ///
    /// Return `false` if `fh` is not the current writer.
    pub fn try_deactivate_writer(&self, locked_inode: &InodeLockedForWriting<'_>, fh: FileHandle) -> bool {
        let mut handles = self.handles.lock().unwrap();
        if let Some(entry) = handles.get_mut(&locked_inode.ino)
            && let Some((writer, state)) = &mut entry.writer
            && fh == *writer
        {
            *state = HandleState::Inactive;
            return true;
        }
        false
    }

    /// Remove the current writer.
    ///
    /// Return `false` if `fh` is not the current writer.
    pub fn try_remove_writer(&self, locked_inode: &InodeLockedForWriting<'_>, fh: FileHandle) -> bool {
        let mut handles = self.handles.lock().unwrap();
        if let Entry::Occupied(mut entry) = handles.entry(locked_inode.ino)
            && let Some((writer, _)) = &entry.get().writer
            && fh == *writer
        {
            entry.get_mut().writer = None;
            if entry.get().is_empty() {
                entry.remove();
            }
            return true;
        }
        false
    }

    /// Remove the current writer if it is inactive.
    ///
    /// Return `false` if there is no inactive writer.
    pub fn try_remove_inactive_writer(&self, locked_inode: &InodeLockedForWriting<'_>) -> bool {
        let mut handles = self.handles.lock().unwrap();
        if let Entry::Occupied(mut entry) = handles.entry(locked_inode.ino)
            && let Some((_, HandleState::Inactive)) = &entry.get().writer
        {
            entry.get_mut().writer = None;
            if entry.get().is_empty() {
                entry.remove();
            }
            return true;
        }
        false
    }

    /// Stop tracking the handle information for this inode, and return `true` if there were any
    /// open handles for the inode.
    pub fn remove_inode(&self, ino: INodeNo) -> bool {
        let mut handles = self.handles.lock().unwrap();
        handles.remove(&ino).is_some()
    }
}

#[derive(Debug)]
pub enum SetWriterError {
    ActiveWriter,
    ActiveReaders,
}
