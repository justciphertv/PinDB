// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Synchronous I/O for a dense file of checksummed prototype pages.
//!
//! The file handle holds an exclusive lock and owns the seek cursor. Callers
//! supply page IDs and generations. The byte layout has no database metadata.

use std::{
    fmt,
    fs::{File, TryLockError},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

#[cfg(all(windows, feature = "windows-direct-journal"))]
use std::os::windows::fs::OpenOptionsExt;

use pindb_types::{Error, PageGeneration, PageId};

use crate::format::{PAGE_SIZE, PageImage, decode_page, encode_page};

const FILE_PAGE_SIZE: u64 = PAGE_SIZE as u64;

/// Page buffers kept on each thread for reuse by [`SnapshotFile::read_image_vec`].
const SPARE_PAGES_KEPT: usize = 4;

thread_local! {
    static SPARE_PAGES: std::cell::RefCell<Vec<Vec<u8>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Whether this thread's spare buffers are full, so a later buffer would just be dropped.
pub(crate) fn spare_page_buffers_full() -> bool {
    SPARE_PAGES
        .try_with(|spare| spare.borrow().len() >= SPARE_PAGES_KEPT)
        .unwrap_or(true)
}

/// How many spare buffers this thread holds.
#[cfg(test)]
pub(crate) fn spare_page_count() -> usize {
    SPARE_PAGES.with(|spare| spare.borrow().len())
}

/// A page-sized buffer for a read that overwrites all of it: a spare one of this thread's, or
/// a new one.
pub(crate) fn page_buffer() -> Vec<u8> {
    SPARE_PAGES
        .try_with(|spare| spare.borrow_mut().pop())
        .ok()
        .flatten()
        .unwrap_or_else(|| vec![0; PAGE_SIZE])
}

/// Keeps a page-sized buffer that nothing references any more for this thread's next page
/// read. Buffers of any other size are dropped.
pub(crate) fn recycle_page_buffer(buffer: Vec<u8>) {
    if buffer.len() != PAGE_SIZE || buffer.capacity() != PAGE_SIZE {
        return;
    }
    // A thread that is exiting has no pool left; the buffer is then just dropped.
    let _ = SPARE_PAGES.try_with(|spare| {
        let mut spare = spare.borrow_mut();
        if spare.len() < SPARE_PAGES_KEPT {
            spare.push(buffer);
        }
    });
}
/// Consecutive pages joined into one tree-file write. On Windows the copy is much cheaper than
/// the requests it saves. Linux showed no end-to-end gain, so it keeps one request per page.
/// Measurements: `benchmarks/raw/page-run-writes`.
const MAX_RUN_PAGES: usize = if cfg!(windows) { 8 } else { 1 };
pub(crate) const MAX_FILE_PAGES: u64 = i64::MAX as u64 / FILE_PAGE_SIZE;

#[derive(Debug)]
#[non_exhaustive]
pub enum FilePageError {
    Io(io::Error),
    Storage(Error),
    Busy,
    NeedsReopen,
    StageFailed,
}

impl fmt::Display for FilePageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "page file I/O failed: {error}"),
            Self::Storage(error) => error.fmt(formatter),
            Self::Busy => formatter.write_str("page file is locked by another handle"),
            Self::StageFailed => {
                formatter.write_str("page stage must be discarded after a failed tree mutation")
            }
            Self::NeedsReopen => formatter.write_str(
                "page file must be reopened after an incomplete mutation or failed sync",
            ),
        }
    }
}

impl std::error::Error for FilePageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Storage(error) => Some(error),
            Self::Busy | Self::NeedsReopen | Self::StageFailed => None,
        }
    }
}

impl From<io::Error> for FilePageError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<Error> for FilePageError {
    fn from(error: Error) -> Self {
        Self::Storage(error)
    }
}

/// Page images published but not yet written to the file. Under the one-flush commit
/// (ADR 0028) a group's pages wait here until the recovery journal names the group, so a device
/// that drops the group's flushed WAL bytes cannot leave its pages in the tree. Every read of
/// the store and of its snapshot files looks here first.
#[derive(Default)]
struct HeldImages {
    /// Entries in `images`, read without the lock so an empty set costs one load.
    count: AtomicUsize,
    images: Mutex<std::collections::BTreeMap<u64, Arc<PageImage>>>,
}

impl HeldImages {
    fn get(&self, id: PageId) -> Result<Option<Arc<PageImage>>, FilePageError> {
        if self.count.load(Ordering::Acquire) == 0 {
            return Ok(None);
        }
        let images = self.images.lock().map_err(|_| FilePageError::NeedsReopen)?;
        Ok(images.get(&id.get()).cloned())
    }

    fn len(&self) -> usize {
        self.count.load(Ordering::Acquire)
    }
}

/// A read-only capability for the same locked tree file. On Windows the clone shares one
/// file object and cursor with the store, so every buffered transfer on either handle is
/// positioned. The version gate still orders publication against snapshot visibility.
pub(crate) struct SnapshotFile {
    file: File,
    held: Arc<HeldImages>,
    #[cfg(not(any(unix, windows)))]
    cursor: Arc<Mutex<()>>,
}

impl SnapshotFile {
    pub(crate) fn read_image(&self, id: PageId) -> Result<PageImage, FilePageError> {
        let mut image = [0; PAGE_SIZE];
        self.read_image_into(id, &mut image)?;
        Ok(image)
    }

    /// [`Self::read_image`] into a buffer on the heap, which a decoded node can then keep.
    pub(crate) fn read_image_vec(&self, id: PageId) -> Result<Vec<u8>, FilePageError> {
        // The read overwrites every byte, so a recycled buffer needs no clearing.
        let mut image = page_buffer();
        let buffer = <&mut PageImage>::try_from(image.as_mut_slice())
            .map_err(|_| Error::Corruption("wrong page size"))?;
        self.read_image_into(id, buffer)?;
        Ok(image)
    }

    fn read_image_into(&self, id: PageId, image: &mut PageImage) -> Result<(), FilePageError> {
        if let Some(held) = self.held.get(id)? {
            *image = *held;
            return Ok(());
        }
        let offset = page_offset(id)?;
        #[cfg(any(unix, windows))]
        let result = read_page_at(&self.file, image, offset);
        #[cfg(not(any(unix, windows)))]
        let result = {
            let _held = self.cursor.lock().map_err(|_| FilePageError::NeedsReopen)?;
            let mut file = &self.file;
            file.seek(SeekFrom::Start(offset))
                .and_then(|_| file.read_exact(image))
        };
        match result {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
                Err(Error::Corruption("truncated snapshot page").into())
            }
            Err(error) => Err(error.into()),
        }
    }
}

/// A file of consecutive page images, accessed through a single locked handle.
pub struct FilePageStore {
    file: File,
    read_cursor: Arc<Mutex<()>>,
    state: PageFileState,
    direct: bool,
    held: Arc<HeldImages>,
}

impl FilePageStore {
    /// Creates and locks a new empty file. An existing path is never truncated.
    pub fn create(path: impl AsRef<Path>) -> Result<Self, FilePageError> {
        Self::open_with_policy(path.as_ref(), true, false)
    }

    /// Locks an existing regular file and checks its length. Each page is
    /// validated when read or overwritten.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, FilePageError> {
        Self::open_with_policy(path.as_ref(), false, false)
    }

    /// Opens an existing file for reading only, under a shared lock that is released when the
    /// store is dropped. Used to read a page without keeping or changing the file: an exclusive
    /// holder (an open database) makes this fail with [`FilePageError::Busy`].
    pub(crate) fn open_shared_for_read(path: &Path) -> Result<Self, FilePageError> {
        let file = File::open(path)?;
        match file.try_lock_shared() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(FilePageError::Busy),
            Err(TryLockError::Error(error)) => return Err(error.into()),
        }
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "page store needs a regular file",
            )
            .into());
        }
        let length = metadata.len();
        Self::from_locked(file, length - length % FILE_PAGE_SIZE, false)
    }

    pub(crate) fn open_journal(path: &Path, create: bool) -> Result<Self, FilePageError> {
        let direct = cfg!(all(windows, feature = "windows-direct-journal"));
        Self::open_with_policy(path, create, direct)
    }

    fn open_with_policy(path: &Path, create: bool, direct: bool) -> Result<Self, FilePageError> {
        let mut options = File::options();
        options.read(true).write(true).create_new(create);
        #[cfg(all(windows, feature = "windows-direct-journal"))]
        if direct {
            const FILE_FLAG_NO_BUFFERING: u32 = 0x2000_0000;
            const FILE_FLAG_WRITE_THROUGH: u32 = 0x8000_0000;
            options.custom_flags(FILE_FLAG_NO_BUFFERING | FILE_FLAG_WRITE_THROUGH);
        }
        let file = options.open(path)?;
        let length = Self::lock_length(&file)?;
        Self::from_locked(file, length, direct)
    }

    pub(crate) fn uses_direct_writes(&self) -> bool {
        self.direct
    }

    /// A failed publication can leave a partial next slot. The recovery
    /// caller must prove that a logged image can replace it before writing.
    pub(crate) fn open_for_replay(path: impl AsRef<Path>) -> Result<(Self, bool), FilePageError> {
        let file = File::options().read(true).write(true).open(path)?;
        let length = Self::lock_length(&file)?;
        let tail = length % FILE_PAGE_SIZE;
        Ok((Self::from_locked(file, length - tail, false)?, tail != 0))
    }

    fn from_locked(file: File, length: u64, direct: bool) -> Result<Self, FilePageError> {
        let state = PageFileState::new(length)?;
        Ok(Self {
            file,
            read_cursor: Arc::new(Mutex::new(())),
            state,
            direct,
            held: Arc::default(),
        })
    }

    fn lock_length(file: &File) -> Result<u64, FilePageError> {
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(FilePageError::Busy),
            Err(TryLockError::Error(error)) => return Err(error.into()),
        }
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "page store needs a regular file",
            )
            .into());
        }
        Ok(metadata.len())
    }

    pub(crate) fn snapshot_file(&self) -> Result<SnapshotFile, FilePageError> {
        Ok(SnapshotFile {
            file: self.file.try_clone()?,
            held: Arc::clone(&self.held),
            #[cfg(not(any(unix, windows)))]
            cursor: Arc::clone(&self.read_cursor),
        })
    }

    /// Counts slots in the aligned file at open plus complete appends.
    pub fn page_count(&self) -> u64 {
        self.state.page_count
    }

    pub fn read(
        &mut self,
        id: PageId,
        generation: PageGeneration,
    ) -> Result<Vec<u8>, FilePageError> {
        let image = self.read_image(id)?;
        Ok(decode_page(&image, id, generation)?.payload.to_vec())
    }

    /// Overwrites a validated slot or appends the next consecutive slot.
    pub fn write(
        &mut self,
        id: PageId,
        generation: PageGeneration,
        payload: &[u8],
    ) -> Result<(), FilePageError> {
        self.refuse_with_held()?;
        #[cfg(any(unix, windows))]
        if !self.direct {
            return self
                .state
                .write(&mut Positioned(&self.file), id, generation, payload);
        }
        let file = &self.file;
        self.state.write(
            &mut PageIo {
                file,
                direct: self.direct,
            },
            id,
            generation,
            payload,
        )
    }

    pub(crate) fn write_checkpoint(&self) -> u64 {
        self.state.completed_writes
    }

    pub(crate) fn require_reopen(&mut self) {
        self.state.needs_reopen = true;
    }

    pub(crate) fn ensure_open(&self) -> Result<(), FilePageError> {
        self.state.ensure_open()
    }

    pub(crate) fn read_image(&self, id: PageId) -> Result<PageImage, FilePageError> {
        if let Some(held) = self.held.get(id)? {
            self.state.ensure_open()?;
            return Ok(*held);
        }
        #[cfg(any(unix, windows))]
        if !self.direct {
            return self.state.read_image(&mut Positioned(&self.file), id);
        }
        let _cursor = self
            .read_cursor
            .lock()
            .map_err(|_| FilePageError::NeedsReopen)?;
        self.state.read_image(
            &mut PageIo {
                file: &self.file,
                direct: self.direct,
            },
            id,
        )
    }

    /// Writes an allocator transition whose old slot and new image have
    /// already been checked by the caller.
    pub(crate) fn write_image(
        &mut self,
        id: PageId,
        image: &PageImage,
    ) -> Result<(), FilePageError> {
        self.refuse_with_held()?;
        self.write_image_unchecked(id, image)
    }

    fn write_image_unchecked(
        &mut self,
        id: PageId,
        image: &PageImage,
    ) -> Result<(), FilePageError> {
        // Buffered tree files share one file object with snapshot readers. Every transfer
        // names its own offset, so a reader's cursor movement can never redirect a write.
        #[cfg(any(unix, windows))]
        if !self.direct {
            return self
                .state
                .write_image(&mut Positioned(&self.file), id, image);
        }
        let file = &self.file;
        self.state.write_image(
            &mut PageIo {
                file,
                direct: self.direct,
            },
            id,
            image,
        )
    }

    /// Writes images checked like those of [`Self::write_image`], joining up to
    /// [`MAX_RUN_PAGES`] consecutive pages into one request. Returns the number of requests. After an error any prefix of the
    /// images may have reached the file, and the store must be reopened.
    pub(crate) fn write_images<'image>(
        &mut self,
        images: impl Iterator<Item = (PageId, &'image PageImage)>,
    ) -> Result<u64, FilePageError> {
        self.refuse_with_held()?;
        self.write_images_unchecked(images)
    }

    /// A write while images are held could be undone by [`Self::write_held`], so the caller
    /// writes them first.
    fn refuse_with_held(&self) -> Result<(), FilePageError> {
        if self.held.len() != 0 {
            return Err(Error::Corruption("page write with unwritten pages").into());
        }
        Ok(())
    }

    fn write_images_unchecked<'image>(
        &mut self,
        images: impl Iterator<Item = (PageId, &'image PageImage)>,
    ) -> Result<u64, FilePageError> {
        #[cfg(any(unix, windows))]
        if !self.direct {
            return self
                .state
                .write_images(&mut Positioned(&self.file), images, MAX_RUN_PAGES);
        }
        // Direct handles take one aligned page per request.
        let mut writes = 0;
        for (id, image) in images {
            self.write_image_unchecked(id, image)?;
            writes += 1;
        }
        Ok(writes)
    }

    /// Takes images checked like those of [`Self::write_image`] as written, without writing
    /// them: reads see them at once, and [`Self::write_held`] writes them later. Returns the
    /// number of images.
    pub(crate) fn hold_images(
        &mut self,
        images: impl Iterator<Item = (PageId, Arc<PageImage>)>,
    ) -> Result<u64, FilePageError> {
        self.state.ensure_open()?;
        let mut held = self
            .held
            .images
            .lock()
            .map_err(|_| FilePageError::NeedsReopen)?;
        let mut count = 0;
        for (id, image) in images {
            self.state.write_offset(id)?;
            held.insert(id.get(), image);
            self.state.page_count = self.state.page_count.max(id.get());
            self.state.completed_writes = self.state.completed_writes.wrapping_add(1);
            count += 1;
        }
        self.held.count.store(held.len(), Ordering::Release);
        Ok(count)
    }

    /// Images taken by [`Self::hold_images`] that are not written yet.
    pub(crate) fn held_images(&self) -> usize {
        self.held.len()
    }

    /// Writes the images taken by [`Self::hold_images`], in page order, then lets reads go to
    /// the file. Held slots past the file's end follow one another from it, so the writes
    /// extend the file without a gap. Returns the number of write requests. After an error the
    /// store must be reopened.
    pub(crate) fn write_held(&mut self) -> Result<u64, FilePageError> {
        if self.held.len() == 0 {
            return Ok(0);
        }
        self.state.ensure_open()?;
        let images: Vec<(PageId, Arc<PageImage>)> = {
            let held = self
                .held
                .images
                .lock()
                .map_err(|_| FilePageError::NeedsReopen)?;
            let mut images = Vec::new();
            images
                .try_reserve_exact(held.len())
                .map_err(|_| Error::LimitExceeded)?;
            for (&id, image) in held.iter() {
                let id = PageId::new(id).ok_or(Error::Corruption("zero held page"))?;
                images.push((id, Arc::clone(image)));
            }
            images
        };
        let written = self.write_images_unchecked(images.iter().map(|(id, image)| (*id, &**image)));
        let writes = match written {
            Ok(writes) => writes,
            Err(error) => {
                self.state.needs_reopen = true;
                return Err(error);
            }
        };
        // The file now holds every image, so readers that miss the set read the same bytes.
        let mut held = self
            .held
            .images
            .lock()
            .map_err(|_| FilePageError::NeedsReopen)?;
        held.clear();
        self.held.count.store(0, Ordering::Release);
        Ok(writes)
    }

    /// Requests synchronization of file content and metadata.
    pub fn sync(&mut self) -> Result<(), FilePageError> {
        if self.held.len() != 0 {
            // A sync promises the file holds what was published.
            return Err(Error::Corruption("tree sync with unwritten pages").into());
        }
        let file = &self.file;
        self.state.sync(|| file.sync_all())
    }
}

#[cfg(unix)]
fn read_page_at(file: &File, buffer: &mut PageImage, offset: u64) -> io::Result<()> {
    use std::os::unix::fs::FileExt;
    file.read_exact_at(buffer, offset)
}

#[cfg(windows)]
fn read_page_at(file: &File, buffer: &mut PageImage, offset: u64) -> io::Result<()> {
    use std::os::windows::fs::FileExt;
    // seek_read uses an explicit offset. It moves the shared cursor as a side
    // effect, which is harmless because buffered writes are positioned too.
    read_exact_positioned(buffer, offset, |remaining, position| {
        file.seek_read(remaining, position)
    })
}

#[cfg(windows)]
fn read_exact_positioned(
    mut buffer: &mut [u8],
    mut offset: u64,
    mut read: impl FnMut(&mut [u8], u64) -> io::Result<usize>,
) -> io::Result<()> {
    while !buffer.is_empty() {
        match read(buffer, offset) {
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(count) => {
                (_, buffer) = buffer.split_at_mut(count);
                offset = offset
                    .checked_add(count as u64)
                    .ok_or(io::ErrorKind::InvalidInput)?;
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

/// Whole-page transfers at an explicit file offset.
trait PageAccess {
    fn read_at(&mut self, image: &mut PageImage, offset: u64) -> io::Result<()>;
    fn write_at(&mut self, pages: &[u8], offset: u64) -> io::Result<()>;
}

/// Cursor-based access. Used for direct journal handles, which are never shared with
/// snapshot readers, and for deterministic test files.
impl<T: Read + Write + Seek> PageAccess for T {
    fn read_at(&mut self, image: &mut PageImage, offset: u64) -> io::Result<()> {
        self.seek(SeekFrom::Start(offset))?;
        self.read_exact(image)
    }

    fn write_at(&mut self, pages: &[u8], offset: u64) -> io::Result<()> {
        self.seek(SeekFrom::Start(offset))?;
        self.write_all(pages)
    }
}

/// Positioned access that never depends on the shared file cursor. On Windows a cloned
/// handle shares one file object, so a snapshot read may move the cursor between a
/// writer's seek and its write; positioned writes make that interleaving harmless.
#[cfg(any(unix, windows))]
struct Positioned<'file>(&'file File);

#[cfg(any(unix, windows))]
impl PageAccess for Positioned<'_> {
    fn read_at(&mut self, image: &mut PageImage, offset: u64) -> io::Result<()> {
        read_page_at(self.0, image, offset)
    }

    fn write_at(&mut self, pages: &[u8], offset: u64) -> io::Result<()> {
        write_pages_at(self.0, pages, offset)
    }
}

#[cfg(unix)]
fn write_pages_at(file: &File, buffer: &[u8], offset: u64) -> io::Result<()> {
    use std::os::unix::fs::FileExt;
    file.write_all_at(buffer, offset)
}

#[cfg(windows)]
fn write_pages_at(file: &File, buffer: &[u8], offset: u64) -> io::Result<()> {
    use std::os::windows::fs::FileExt;
    write_all_positioned(buffer, offset, |remaining, position| {
        file.seek_write(remaining, position)
    })
}

#[cfg(windows)]
fn write_all_positioned(
    mut buffer: &[u8],
    mut offset: u64,
    mut write: impl FnMut(&[u8], u64) -> io::Result<usize>,
) -> io::Result<()> {
    while !buffer.is_empty() {
        match write(buffer, offset) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(count) => {
                buffer = &buffer[count..];
                offset = offset
                    .checked_add(count as u64)
                    .ok_or(io::ErrorKind::InvalidInput)?;
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

// Direct journal handles accept one aligned page per request. A short
// transfer must fail rather than retry at an unaligned address or offset.
#[repr(align(8192))]
struct AlignedPage(PageImage);

struct PageIo<'file> {
    file: &'file File,
    direct: bool,
}

impl Read for PageIo<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if !self.direct {
            return self.file.read(buffer);
        }
        if buffer.len() != PAGE_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "direct reads require one page",
            ));
        }
        let mut page = AlignedPage([0; PAGE_SIZE]);
        if self.file.read(&mut page.0)? != PAGE_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "short direct page read",
            ));
        }
        buffer.copy_from_slice(&page.0);
        Ok(PAGE_SIZE)
    }
}

impl Write for PageIo<'_> {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        if !self.direct {
            return self.file.write(buffer);
        }
        let bytes = <&PageImage>::try_from(buffer).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "direct writes require one page",
            )
        })?;
        let page = AlignedPage(*bytes);
        if self.file.write(&page.0)? != PAGE_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "short direct page write",
            ));
        }
        Ok(PAGE_SIZE)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl Seek for PageIo<'_> {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        self.file.seek(position)
    }
}

/// Operations over an exclusive cursor. Tests can supply a deterministic file
/// that produces short transfers and errors through the same code paths.
struct PageFileState {
    page_count: u64,
    needs_reopen: bool,
    completed_writes: u64,
}

impl PageFileState {
    fn new(length: u64) -> Result<Self, FilePageError> {
        if !length.is_multiple_of(FILE_PAGE_SIZE) {
            return Err(Error::Corruption("page file has a partial tail").into());
        }
        if length > i64::MAX as u64 {
            return Err(Error::LimitExceeded.into());
        }
        Ok(Self {
            page_count: length / FILE_PAGE_SIZE,
            needs_reopen: false,
            completed_writes: 0,
        })
    }

    fn ensure_open(&self) -> Result<(), FilePageError> {
        if self.needs_reopen {
            return Err(FilePageError::NeedsReopen);
        }
        Ok(())
    }

    #[cfg(test)]
    fn read(
        &self,
        file: &mut impl PageAccess,
        id: PageId,
        generation: PageGeneration,
    ) -> Result<Vec<u8>, FilePageError> {
        let image = self.read_image(file, id)?;
        Ok(decode_page(&image, id, generation)?.payload.to_vec())
    }

    fn read_image(
        &self,
        file: &mut impl PageAccess,
        id: PageId,
    ) -> Result<PageImage, FilePageError> {
        self.ensure_open()?;
        if id.get() > self.page_count {
            return Err(Error::PageNotFound(id).into());
        }
        let mut image = [0; PAGE_SIZE];
        match file.read_at(&mut image, page_offset(id)?) {
            Ok(()) => Ok(image),
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
                Err(Error::Corruption("truncated page image").into())
            }
            Err(error) => Err(error.into()),
        }
    }

    fn write(
        &mut self,
        file: &mut impl PageAccess,
        id: PageId,
        generation: PageGeneration,
        payload: &[u8],
    ) -> Result<(), FilePageError> {
        self.ensure_open()?;
        self.write_offset(id)?;
        let image = encode_page(id, generation, payload)?;
        if id.get() <= self.page_count {
            decode_page(&self.read_image(file, id)?, id, generation)?;
        }
        self.write_image(file, id, &image)
    }

    fn write_image(
        &mut self,
        file: &mut impl PageAccess,
        id: PageId,
        image: &PageImage,
    ) -> Result<(), FilePageError> {
        self.ensure_open()?;
        let offset = self.write_offset(id)?;
        self.record_write_result(file.write_at(image, offset))?;
        self.page_count = self.page_count.max(id.get());
        self.completed_writes = self.completed_writes.wrapping_add(1);
        Ok(())
    }

    /// See [`FilePageStore::write_images`].
    fn write_images<'image>(
        &mut self,
        file: &mut impl PageAccess,
        images: impl Iterator<Item = (PageId, &'image PageImage)>,
        max_run: usize,
    ) -> Result<u64, FilePageError> {
        let follows = |last: PageId, id: PageId| last.get().checked_add(1) == Some(id.get());
        let mut images = images.peekable();
        let mut run = Vec::new();
        let mut writes = 0;
        while let Some((first, image)) = images.next() {
            writes += 1;
            run.clear();
            // Joining is only an optimization: without room for a run, write page by page.
            if max_run < 2
                || !images.peek().is_some_and(|(id, _)| follows(first, *id))
                || run.try_reserve_exact(max_run * PAGE_SIZE).is_err()
            {
                self.write_image(file, first, image)?;
                continue;
            }
            run.extend_from_slice(image);
            let mut last = first;
            while run.len() < max_run * PAGE_SIZE
                && let Some((id, image)) = images.next_if(|(id, _)| follows(last, *id))
            {
                run.extend_from_slice(image);
                last = id;
            }
            self.write_run(file, first, last, &run)?;
        }
        Ok(writes)
    }

    /// Writes the consecutive page images `first..=last`.
    fn write_run(
        &mut self,
        file: &mut impl PageAccess,
        first: PageId,
        last: PageId,
        pages: &[u8],
    ) -> Result<(), FilePageError> {
        self.ensure_open()?;
        page_offset(last)?;
        let offset = self.write_offset(first)?;
        self.record_write_result(file.write_at(pages, offset))?;
        self.page_count = self.page_count.max(last.get());
        let count = last.get() - first.get() + 1;
        self.completed_writes = self.completed_writes.wrapping_add(count);
        Ok(())
    }

    fn write_offset(&self, id: PageId) -> Result<u64, FilePageError> {
        let offset = page_offset(id)?;
        if id.get() > self.page_count + 1 {
            return Err(Error::PageNotFound(id).into());
        }
        Ok(offset)
    }

    fn sync(&mut self, sync: impl FnOnce() -> io::Result<()>) -> Result<(), FilePageError> {
        self.ensure_open()?;
        self.record_write_result(sync())
    }

    fn record_write_result(&mut self, result: io::Result<()>) -> Result<(), FilePageError> {
        if let Err(error) = result {
            self.needs_reopen = true;
            return Err(error.into());
        }
        Ok(())
    }
}

fn page_offset(id: PageId) -> Result<u64, Error> {
    let end = id
        .get()
        .checked_mul(FILE_PAGE_SIZE)
        .filter(|&end| end <= i64::MAX as u64)
        .ok_or(Error::LimitExceeded)?;
    Ok(end - FILE_PAGE_SIZE)
}

#[cfg(test)]
pub(crate) mod tests {
    #[cfg(windows)]
    #[test]
    fn positioned_reader_retries_short_and_interrupted_reads() {
        let mut calls = Vec::new();
        let mut buf = [0; 5];
        read_exact_positioned(&mut buf, 40, |chunk, offset| {
            calls.push(offset);
            if calls.len() == 1 {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let count = chunk.len().min(2);
            chunk[..count].fill(offset as u8);
            Ok(count)
        })
        .unwrap();
        assert_eq!(calls, [40, 40, 42, 44]);
        assert_eq!(buf, [40, 40, 42, 42, 44]);
        assert_eq!(
            read_exact_positioned(&mut buf, 0, |_, _| Ok(0))
                .unwrap_err()
                .kind(),
            io::ErrorKind::UnexpectedEof
        );
    }

    use super::*;
    use std::{
        fs,
        io::Cursor,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    pub(crate) struct TempFile {
        directory: PathBuf,
        pub(crate) path: PathBuf,
        extra_paths: Vec<PathBuf>,
    }

    impl TempFile {
        pub(crate) fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            loop {
                let serial = NEXT.fetch_add(1, Ordering::Relaxed);
                let directory = std::env::temp_dir()
                    .join(format!("pindb-file-pages-{}-{serial}", std::process::id()));
                match fs::create_dir(&directory) {
                    Ok(()) => {
                        let path = directory.join("pages.pin");
                        return Self {
                            directory,
                            path,
                            extra_paths: Vec::new(),
                        };
                    }
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(error) => panic!("could not create test directory: {error}"),
                }
            }
        }
    }

    impl TempFile {
        pub(crate) fn track_extra(&mut self, path: PathBuf) {
            self.extra_paths.push(path);
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.path);
            // A clean shutdown leaves a record beside the tree file.
            let _ = crate::clean_close::remove(&self.path);
            for path in &self.extra_paths {
                let _ = fs::remove_file(path);
            }
            let _ = fs::remove_dir(&self.directory);
        }
    }

    const GEN: PageGeneration = PageGeneration::INITIAL;

    fn id(value: u64) -> PageId {
        PageId::new(value).unwrap()
    }

    #[test]
    fn file_is_exclusively_locked_and_pages_reopen_at_stable_offsets() {
        let temp = TempFile::new();
        let mut store = FilePageStore::create(&temp.path).unwrap();
        assert_eq!(store.page_count(), 0);
        assert!(matches!(
            FilePageStore::open(&temp.path),
            Err(FilePageError::Busy)
        ));
        assert!(matches!(
            FilePageStore::create(&temp.path),
            Err(FilePageError::Io(error)) if error.kind() == io::ErrorKind::AlreadyExists
        ));

        assert!(matches!(
            store.write(id(2), GEN, b"gap"),
            Err(FilePageError::Storage(Error::PageNotFound(page))) if page == id(2)
        ));
        store.write(id(1), GEN, b"one").unwrap();
        store.write(id(2), GEN, b"two").unwrap();
        assert_eq!(store.page_count(), 2);
        assert!(
            store
                .write(id(1), GEN.checked_next().unwrap(), b"wrong generation")
                .is_err()
        );
        store.write(id(1), GEN, b"updated").unwrap();
        store.sync().unwrap();
        drop(store);

        // On Unix a child that another test is starting shares this lock until it calls exec.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut store = loop {
            match FilePageStore::open(&temp.path) {
                Err(FilePageError::Busy) if cfg!(unix) && std::time::Instant::now() < deadline => {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                result => break result.unwrap(),
            }
        };
        assert_eq!(store.page_count(), 2);
        assert_eq!(store.read(id(2), GEN).unwrap(), b"two");
        assert_eq!(store.read(id(1), GEN).unwrap(), b"updated");
    }

    #[cfg(windows)]
    #[test]
    fn positioned_writer_retries_short_and_interrupted_writes() {
        let mut calls = Vec::new();
        write_all_positioned(&[1, 2, 3, 4, 5], 40, |chunk, offset| {
            calls.push((offset, chunk.len()));
            if calls.len() == 1 {
                return Err(io::ErrorKind::Interrupted.into());
            }
            Ok(chunk.len().min(2))
        })
        .unwrap();
        assert_eq!(calls, [(40, 5), (40, 5), (42, 3), (44, 1)]);
        assert_eq!(
            write_all_positioned(&[1], 0, |_, _| Ok(0))
                .unwrap_err()
                .kind(),
            io::ErrorKind::WriteZero
        );
    }

    #[test]
    fn a_recycled_buffer_is_overwritten_by_the_next_read() {
        let temp = TempFile::new();
        let mut store = FilePageStore::create(&temp.path).unwrap();
        store.write(id(1), GEN, b"first page").unwrap();
        let snapshot = store.snapshot_file().unwrap();
        // Wrong sizes are refused; a page-sized buffer full of junk is kept and reused.
        recycle_page_buffer(vec![0xaa; PAGE_SIZE - 1]);
        recycle_page_buffer(vec![0xaa; PAGE_SIZE]);
        assert_eq!(SPARE_PAGES.with(|spare| spare.borrow().len()), 1);
        let image = snapshot.read_image_vec(id(1)).unwrap();
        assert_eq!(SPARE_PAGES.with(|spare| spare.borrow().len()), 0);
        assert_eq!(
            image.as_slice(),
            snapshot.read_image(id(1)).unwrap().as_slice()
        );
        assert_eq!(
            decode_page(&image, id(1), GEN).unwrap().payload,
            b"first page"
        );
        for _ in 0..SPARE_PAGES_KEPT + 2 {
            recycle_page_buffer(vec![0; PAGE_SIZE]);
        }
        assert_eq!(
            SPARE_PAGES.with(|spare| spare.borrow().len()),
            SPARE_PAGES_KEPT
        );
    }

    /// Snapshot readers share the store's file object (on Windows, one file pointer).
    /// Concurrent reads must never redirect a page write to another offset.
    #[test]
    fn snapshot_reads_never_redirect_concurrent_page_writes() {
        const PAGES: u64 = 64;
        const ROUNDS: u64 = 40;
        let temp = TempFile::new();
        let mut store = FilePageStore::create(&temp.path).unwrap();
        for page in 1..=PAGES {
            store.write(id(page), GEN, &page.to_le_bytes()).unwrap();
        }
        let snapshot = store.snapshot_file().unwrap();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let readers: Vec<_> = (0..3)
            .map(|reader| {
                let snapshot = store.snapshot_file().unwrap();
                let stop = std::sync::Arc::clone(&stop);
                std::thread::spawn(move || {
                    let mut reads = 0u64;
                    let mut page = reader + 1;
                    while !stop.load(Ordering::Relaxed) {
                        let image = snapshot.read_image(id(page)).unwrap();
                        decode_page(&image, id(page), GEN).unwrap();
                        page = page % PAGES + 1;
                        reads += 1;
                    }
                    reads
                })
            })
            .collect();
        for round in 0..ROUNDS {
            for page in 1..=PAGES {
                let value = round * PAGES + page;
                let image = encode_page(id(page), GEN, &value.to_le_bytes()).unwrap();
                store.write_image(id(page), &image).unwrap();
            }
        }
        stop.store(true, Ordering::Relaxed);
        let reads: u64 = readers.into_iter().map(|r| r.join().unwrap()).sum();
        assert!(reads > 0);
        let last = (ROUNDS - 1) * PAGES;
        for page in 1..=PAGES {
            let image = snapshot.read_image(id(page)).unwrap();
            let payload = decode_page(&image, id(page), GEN).unwrap().payload;
            assert_eq!(payload, (last + page).to_le_bytes(), "page {page}");
        }
        assert_eq!(store.page_count(), PAGES);
    }

    #[test]
    fn lock_excludes_a_separate_process() {
        const LOCK_PATH: &str = "PINDB_TEST_FILE_LOCK_PATH";
        if let Some(path) = std::env::var_os(LOCK_PATH) {
            assert!(matches!(
                FilePageStore::open(path),
                Err(FilePageError::Busy)
            ));
            return;
        }

        let temp = TempFile::new();
        let store = FilePageStore::create(&temp.path).unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "file_pages::tests::lock_excludes_a_separate_process",
            ])
            .env(LOCK_PATH, &temp.path)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("1 passed"),
            "{stdout}"
        );
        drop(store);
    }

    #[test]
    fn reopening_detects_a_torn_overwrite_even_when_length_is_aligned() {
        let mut state = PageFileState::new(0).unwrap();
        let mut io = FaultIo::new(37);
        let original = [7; crate::format::MAX_PAYLOAD_SIZE];
        let replacement = [9; crate::format::MAX_PAYLOAD_SIZE];
        state.write(&mut io, id(1), GEN, &original).unwrap();
        state.write(&mut io, id(2), GEN, b"neighbor").unwrap();
        io.write_budget = Some(513);

        assert!(matches!(
            state.write(&mut io, id(1), GEN, &replacement),
            Err(FilePageError::Io(error)) if error.kind() == io::ErrorKind::WriteZero
        ));
        assert!(matches!(
            state.read(&mut io, id(2), GEN),
            Err(FilePageError::NeedsReopen)
        ));
        let reopened = PageFileState::new(io.bytes.get_ref().len() as u64).unwrap();
        assert_eq!(reopened.page_count, 2);
        assert!(matches!(
            reopened.read(&mut io, id(1), GEN),
            Err(FilePageError::Storage(Error::Corruption(_)))
        ));
        assert_eq!(reopened.read(&mut io, id(2), GEN).unwrap(), b"neighbor");
    }

    #[test]
    fn truncated_files_and_checksum_failures_are_reported() {
        let temp = TempFile::new();
        fs::write(&temp.path, [0]).unwrap();
        assert!(matches!(
            FilePageStore::open(&temp.path),
            Err(FilePageError::Storage(Error::Corruption(_)))
        ));

        let mut image = encode_page(id(1), GEN, b"original").unwrap();
        image[64] ^= 1;
        fs::write(&temp.path, image).unwrap();
        let mut store = FilePageStore::open(&temp.path).unwrap();
        assert!(matches!(
            store.read(id(1), GEN),
            Err(FilePageError::Storage(Error::Corruption(_)))
        ));
        assert!(matches!(
            store.write(id(1), GEN, b"replacement"),
            Err(FilePageError::Storage(Error::Corruption(_)))
        ));
        drop(store);
        assert_eq!(fs::read(&temp.path).unwrap(), image);
    }

    #[test]
    fn failed_append_does_not_publish_a_page_and_requires_reopen() {
        let mut state = PageFileState::new(0).unwrap();
        let mut io = FaultIo::new(13);
        io.write_budget = Some(513);
        assert!(matches!(
            state.write(&mut io, id(1), GEN, b"page"),
            Err(FilePageError::Io(error)) if error.kind() == io::ErrorKind::WriteZero
        ));
        assert_eq!(state.page_count, 0);
        assert_eq!(io.bytes.get_ref().len(), 513);
        assert!(matches!(
            state.write(&mut io, id(1), GEN, b"retry"),
            Err(FilePageError::NeedsReopen)
        ));
        assert!(PageFileState::new(513).is_err());
    }

    #[test]
    fn short_and_interrupted_transfers_are_retried_and_sync_errors_stop_access() {
        let mut state = PageFileState::new(0).unwrap();
        let mut io = FaultIo::new(17);
        io.interrupt_write = true;
        state.write(&mut io, id(1), GEN, b"page").unwrap();
        io.interrupt_read = true;
        assert_eq!(state.read(&mut io, id(1), GEN).unwrap(), b"page");

        assert!(matches!(
            state.sync(|| Err(io::Error::other("injected sync failure"))),
            Err(FilePageError::Io(_))
        ));
        assert!(matches!(
            state.read(&mut io, id(1), GEN),
            Err(FilePageError::NeedsReopen)
        ));
        assert!(matches!(
            state.sync(|| panic!("stopped handle called sync")),
            Err(FilePageError::NeedsReopen)
        ));
    }

    const RUN: usize = 8;

    fn images(ids: impl IntoIterator<Item = u64>, tag: u8) -> Vec<(PageId, PageImage)> {
        ids.into_iter()
            .map(|page| {
                let payload = [tag, page as u8];
                (id(page), encode_page(id(page), GEN, &payload).unwrap())
            })
            .collect()
    }

    fn borrowed(images: &[(PageId, PageImage)]) -> impl Iterator<Item = (PageId, &PageImage)> {
        images.iter().map(|(id, image)| (*id, image))
    }

    #[test]
    fn consecutive_images_share_a_write_and_leave_the_same_bytes() {
        let run = RUN as u64;
        let batches = [
            (images(1..=2 * run + 1, 1), 3),
            (images([1, 3, 4, 5, 9, 11, 12], 2), 4),
            // The last run overwrites the final slot and appends behind it.
            (images([2, 2 * run + 1, 2 * run + 2, 2 * run + 3], 3), 2),
            (images([4, 3, 2], 4), 3),
            (images([], 5), 0),
        ];
        let (mut joined, mut single) = (FaultIo::new(4_099), FaultIo::new(usize::MAX));
        let mut joined_state = PageFileState::new(0).unwrap();
        let mut single_state = PageFileState::new(0).unwrap();
        for (batch, writes) in &batches {
            joined.interrupt_write = true;
            let done = joined_state.write_images(&mut joined, borrowed(batch), RUN);
            assert_eq!(done.unwrap(), *writes);
            let done = single_state.write_images(&mut single, borrowed(batch), 1);
            assert_eq!(done.unwrap(), batch.len() as u64);
            assert_eq!(joined.bytes.get_ref(), single.bytes.get_ref());
            assert_eq!(joined_state.page_count, single_state.page_count);
            assert_eq!(joined_state.completed_writes, single_state.completed_writes);
        }
    }

    #[test]
    fn a_failed_run_publishes_no_page_of_it_and_requires_reopen() {
        let batch = images(1..=5, 1);
        let mut state = PageFileState::new(0).unwrap();
        let mut io = FaultIo::new(usize::MAX);
        state
            .write_images(&mut io, borrowed(&batch[..1]), RUN)
            .unwrap();
        io.write_budget = Some(2 * PAGE_SIZE + 7);
        assert!(matches!(
            state.write_images(&mut io, borrowed(&batch[1..]), RUN),
            Err(FilePageError::Io(error)) if error.kind() == io::ErrorKind::WriteZero
        ));
        assert_eq!((state.page_count, state.completed_writes), (1, 1));
        assert!(matches!(
            state.write_images(&mut io, borrowed(&batch), RUN),
            Err(FilePageError::NeedsReopen)
        ));
    }

    #[test]
    fn a_run_cannot_leave_a_hole_in_the_file() {
        let mut state = PageFileState::new(0).unwrap();
        let mut io = FaultIo::new(usize::MAX);
        assert!(matches!(
            state.write_images(&mut io, borrowed(&images([2, 3], 1)), RUN),
            Err(FilePageError::Storage(Error::PageNotFound(page))) if page == id(2)
        ));
        assert!(io.bytes.get_ref().is_empty());
    }

    struct FaultIo {
        bytes: Cursor<Vec<u8>>,
        chunk_size: usize,
        write_budget: Option<usize>,
        interrupt_read: bool,
        interrupt_write: bool,
    }

    impl FaultIo {
        fn new(chunk_size: usize) -> Self {
            Self {
                bytes: Cursor::new(Vec::new()),
                chunk_size,
                write_budget: None,
                interrupt_read: false,
                interrupt_write: false,
            }
        }
    }

    impl Seek for FaultIo {
        fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
            self.bytes.seek(position)
        }
    }

    impl Read for FaultIo {
        fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
            if std::mem::take(&mut self.interrupt_read) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let count = output.len().min(self.chunk_size);
            self.bytes.read(&mut output[..count])
        }
    }

    impl Write for FaultIo {
        fn write(&mut self, input: &[u8]) -> io::Result<usize> {
            if std::mem::take(&mut self.interrupt_write) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let count = input
                .len()
                .min(self.chunk_size)
                .min(self.write_budget.unwrap_or(usize::MAX));
            let written = self.bytes.write(&input[..count])?;
            if let Some(budget) = &mut self.write_budget {
                *budget -= written;
            }
            Ok(written)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
}
