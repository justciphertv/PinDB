// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! A bounded multi-producer queue feeding one WAL-backed tree writer.

use std::{
    fmt, io,
    sync::{
        Arc, Mutex, PoisonError,
        mpsc::{Receiver, SyncSender, TrySendError, sync_channel},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use crate::{
    btree::{MAX_KEY_SIZE, MAX_VALUE_SIZE},
    file_pages::FilePageError,
    wal_file::WalFileError,
    wal_tree::{
        GroupWriteError, MAX_GROUP_COMMITS, WalBatchResults, WalCommitPhaseTimings, WalMutation,
        WalTree, WalTreeError, WalWriteBatch,
    },
};

/// Maximum number of mutations in a queued transaction.
pub const MAX_QUEUED_MUTATIONS: usize = 1024;

/// A key mutation that can be moved to the writer thread.
pub enum WalOwnedMutation {
    Insert { key: Vec<u8>, value: Vec<u8> },
    Delete { key: Vec<u8> },
}

impl WalOwnedMutation {
    fn borrowed(&self) -> WalMutation<'_> {
        match self {
            Self::Insert { key, value } => WalMutation::Insert { key, value },
            Self::Delete { key } => WalMutation::Delete { key },
        }
    }

    fn fits(&self) -> bool {
        match self {
            Self::Insert { key, value } => {
                key.len() <= MAX_KEY_SIZE && value.len() <= MAX_VALUE_SIZE
            }
            Self::Delete { key } => key.len() <= MAX_KEY_SIZE,
        }
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum WalCommitQueueError {
    /// The request was rejected before admission.
    Full,
    /// The request was never attempted.
    Closed,
    /// The request exceeded the queue's mutation, key, or value bounds.
    RequestTooLarge,
    /// The worker stopped before reporting an outcome for an accepted request.
    OutcomeUnknown,
    /// The worker panicked and could not return the tree.
    WorkerPanicked,
    /// The tree reported an error. I/O failures can require recovery.
    Commit(Arc<WalTreeError>),
}

impl fmt::Display for WalCommitQueueError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Full => formatter.write_str("commit queue is full"),
            Self::Closed => formatter.write_str("commit queue is closed"),
            Self::RequestTooLarge => formatter.write_str("queued transaction exceeds input limits"),
            Self::OutcomeUnknown => {
                formatter.write_str("worker stopped before reporting the commit outcome")
            }
            Self::WorkerPanicked => formatter.write_str("commit worker panicked"),
            Self::Commit(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for WalCommitQueueError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Commit(error) => Some(error.as_ref()),
            _ => None,
        }
    }
}

type Outcome = Result<WalBatchResults, WalCommitQueueError>;

struct Request {
    transaction_id: u64,
    mutations: Vec<WalOwnedMutation>,
    reply: SyncSender<Outcome>,
    timing: Option<(Instant, Duration)>,
}

/// Timing for one drained group. Wait fields are maxima across its requests.
#[derive(Clone, Copy, Debug)]
pub struct WalQueueGroupSample {
    pub requests: usize,
    pub admission: Duration,
    pub queued: Duration,
    pub formation: Duration,
    pub service: Duration,
    pub first_transaction_id: u64,
    /// Maximum time from enqueue entry to the end of worker service.
    /// Producer wake-up and receipt delivery after the worker are excluded.
    pub oldest_request: Duration,
    /// Absent if preparation rejected a group and requests were retried separately.
    pub commit: Option<WalCommitPhaseTimings>,
}

type GroupObserver = Arc<dyn Fn(WalQueueGroupSample) + Send + Sync>;

/// A cloneable producer for one bounded WAL commit queue.
#[derive(Clone)]
pub struct WalCommitQueue {
    // Closing this one sender closes admission for every producer. The
    // worker can still drain accepted requests from the receiver.
    sender: Arc<Mutex<Option<SyncSender<Request>>>>,
    group_limit: usize,
    observer: Option<GroupObserver>,
}

/// Owns the one worker that has exclusive use of the tree.
pub struct WalCommitWorker {
    queue: WalCommitQueue,
    handle: Option<JoinHandle<WalTree>>,
}

/// A receipt for an accepted write. Dropping it does not cancel the write.
pub struct WalCommitReceipt {
    reply: Receiver<Outcome>,
}

impl WalCommitReceipt {
    pub fn wait(self) -> Outcome {
        self.reply
            .recv()
            .unwrap_or(Err(WalCommitQueueError::OutcomeUnknown))
    }
}

impl WalCommitQueue {
    /// Starts a worker with room for the given number of pending requests,
    /// in addition to the group currently being processed.
    pub fn start(tree: WalTree, capacity: usize) -> io::Result<(Self, WalCommitWorker)> {
        Self::start_with(tree, capacity, MAX_GROUP_COMMITS, None)
    }

    /// Allows experiments with a lower drain cap and group instrumentation.
    /// No batching delay is introduced. The observer runs on the worker thread.
    pub fn start_profiled(
        tree: WalTree,
        capacity: usize,
        group_limit: usize,
        observer: impl Fn(WalQueueGroupSample) + Send + Sync + 'static,
    ) -> io::Result<(Self, WalCommitWorker)> {
        Self::start_with(tree, capacity, group_limit, Some(Arc::new(observer)))
    }

    fn start_with(
        tree: WalTree,
        capacity: usize,
        group_limit: usize,
        observer: Option<GroupObserver>,
    ) -> io::Result<(Self, WalCommitWorker)> {
        if capacity == 0 || !(1..=MAX_GROUP_COMMITS).contains(&group_limit) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid commit queue limits",
            ));
        }
        let (mut queue, receiver) = Self::channel(capacity);
        queue.group_limit = group_limit;
        queue.observer = observer;
        let worker = WalCommitWorker::spawn(tree, queue.clone(), receiver)?;
        Ok((queue, worker))
    }

    /// Admits a transaction without waiting for a free slot. A full queue
    /// rejects this request before it reaches the worker.
    pub fn enqueue(
        &self,
        transaction_id: u64,
        mutations: Vec<WalOwnedMutation>,
    ) -> Result<WalCommitReceipt, WalCommitQueueError> {
        let started = self.observer.as_ref().map(|_| Instant::now());
        if mutations.len() > MAX_QUEUED_MUTATIONS || !mutations.iter().all(WalOwnedMutation::fits) {
            return Err(WalCommitQueueError::RequestTooLarge);
        }
        let (reply, response) = sync_channel(1);
        // A poisoned admission lock means a thread panicked while admitting or closing.
        // The queue's state is then unknown, so it admits nothing further. No request has
        // reached the worker yet, so refusing is safe and needs no recovery.
        let guard = self
            .sender
            .lock()
            .map_err(|_| WalCommitQueueError::Closed)?;
        let sender = guard.as_ref().ok_or(WalCommitQueueError::Closed)?;
        sender
            .try_send(Request {
                transaction_id,
                mutations,
                reply,
                timing: started.map(|start| {
                    let accepted = Instant::now();
                    (accepted, accepted - start)
                }),
            })
            .map_err(|error| match error {
                TrySendError::Full(_) => WalCommitQueueError::Full,
                TrySendError::Disconnected(_) => WalCommitQueueError::Closed,
            })?;
        Ok(WalCommitReceipt { reply: response })
    }

    /// Admits a transaction and waits for its commit outcome.
    pub fn write_batch(&self, transaction_id: u64, mutations: Vec<WalOwnedMutation>) -> Outcome {
        self.enqueue(transaction_id, mutations)?.wait()
    }

    fn channel(capacity: usize) -> (Self, Receiver<Request>) {
        let (sender, receiver) = sync_channel(capacity);
        (
            Self {
                sender: Arc::new(Mutex::new(Some(sender))),
                group_limit: MAX_GROUP_COMMITS,
                observer: None,
            },
            receiver,
        )
    }

    fn close(&self) {
        // Closing must still drop the sender after a poisoning panic, or the worker would
        // never see the channel disconnect and shutdown would hang. The guarded value is
        // only an Option, so taking it is valid whatever the panicking thread was doing.
        self.sender
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
    }
}

impl WalCommitWorker {
    fn spawn(
        tree: WalTree,
        queue: WalCommitQueue,
        receiver: Receiver<Request>,
    ) -> io::Result<Self> {
        let control = queue.clone();
        let handle = thread::Builder::new()
            .name("pincore-wal-writer".to_owned())
            .spawn(move || run_worker(tree, receiver, control, WalTree::write_group_classified))?;
        Ok(Self {
            queue,
            handle: Some(handle),
        })
    }

    /// Closes admission, waits for the worker, and returns the tree. If a
    /// commit required recovery, the returned tree still requires reopen.
    pub fn shutdown(mut self) -> Result<WalTree, WalCommitQueueError> {
        self.queue.close();
        self.handle
            .take()
            .expect("worker handle")
            .join()
            .map_err(|_| WalCommitQueueError::WorkerPanicked)
    }
}

impl Drop for WalCommitWorker {
    fn drop(&mut self) {
        // A dropped owner closes admission, but only shutdown waits for join.
        self.queue.close();
    }
}

fn run_worker(
    mut tree: WalTree,
    receiver: Receiver<Request>,
    control: WalCommitQueue,
    mut write_group: impl FnMut(
        &mut WalTree,
        &[WalWriteBatch<'_>],
        Option<&mut WalCommitPhaseTimings>,
    ) -> Result<Vec<WalBatchResults>, GroupWriteError>,
) -> WalTree {
    let mut pending = Vec::with_capacity(MAX_GROUP_COMMITS);
    while let Ok(first) = receiver.recv() {
        let started = control.observer.as_ref().map(|_| Instant::now());
        pending.push(first);
        // Drain only what is already queued. A lone request commits now.
        pending.extend(receiver.try_iter().take(control.group_limit - 1));
        let mut sample = started.map(|start| {
            let formed = Instant::now();
            let mut admission = Duration::ZERO;
            let mut queued = Duration::ZERO;
            let mut oldest_request = Duration::ZERO;
            for (accepted, elapsed) in pending.iter().filter_map(|request| request.timing) {
                let wait = formed.saturating_duration_since(accepted);
                admission = admission.max(elapsed);
                queued = queued.max(wait);
                oldest_request = oldest_request.max(elapsed + wait);
            }
            (
                formed,
                WalQueueGroupSample {
                    requests: pending.len(),
                    admission,
                    queued,
                    formation: formed - start,
                    service: Duration::ZERO,
                    first_transaction_id: pending[0].transaction_id,
                    oldest_request,
                    commit: Some(WalCommitPhaseTimings::default()),
                },
            )
        });
        let halted = resolve_requests(
            &mut tree,
            &mut pending,
            &mut write_group,
            sample.as_mut().map(|(_, sample)| &mut sample.commit),
        );
        if let (Some(observer), Some((formed, mut sample))) = (&control.observer, sample) {
            sample.service = formed.elapsed();
            sample.oldest_request += sample.service;
            observer(sample);
        }
        if halted {
            control.close();
            for request in receiver.try_iter() {
                let _ = request.reply.send(Err(WalCommitQueueError::Closed));
            }
            break;
        }
    }
    tree
}

fn resolve_requests(
    tree: &mut WalTree,
    pending: &mut Vec<Request>,
    write_group: impl FnOnce(
        &mut WalTree,
        &[WalWriteBatch<'_>],
        Option<&mut WalCommitPhaseTimings>,
    ) -> Result<Vec<WalBatchResults>, GroupWriteError>,
    mut timings: Option<&mut Option<WalCommitPhaseTimings>>,
) -> bool {
    if pending.len() > 1 {
        let borrowed: Vec<Vec<_>> = pending
            .iter()
            .map(|request| {
                request
                    .mutations
                    .iter()
                    .map(WalOwnedMutation::borrowed)
                    .collect()
            })
            .collect();
        let batches: Vec<_> = pending
            .iter()
            .zip(&borrowed)
            .map(|(request, mutations)| WalWriteBatch {
                transaction_id: request.transaction_id,
                mutations,
            })
            .collect();
        match write_group(
            tree,
            &batches,
            timings.as_mut().and_then(|phase| phase.as_mut()),
        ) {
            Ok(results) => {
                for (request, result) in pending.drain(..).zip(results) {
                    let _ = request.reply.send(Ok(result));
                }
                return false;
            }
            Err(GroupWriteError::Commit(error)) => {
                // Recovery can see a complete prefix. Never retry any member
                // after entering the WAL append and publication path.
                let error = Arc::new(error);
                for request in pending.drain(..) {
                    let _ = request
                        .reply
                        .send(Err(WalCommitQueueError::Commit(Arc::clone(&error))));
                }
                return true;
            }
            Err(GroupWriteError::Prepare(_)) => {
                // No I/O occurred. Re-stage each request in order so an
                // invalid input or an aggregate frame limit cannot fail peers.
                if let Some(sample) = timings.take() {
                    *sample = None;
                }
            }
        }
    }

    let mut halted = false;
    for request in pending.drain(..) {
        if halted {
            let _ = request.reply.send(Err(WalCommitQueueError::Closed));
            continue;
        }
        let mutations: Vec<_> = request
            .mutations
            .iter()
            .map(WalOwnedMutation::borrowed)
            .collect();
        let committed = match timings.as_mut().and_then(|phase| phase.as_mut()) {
            Some(timing) => {
                tree.write_queued_batch_profiled(request.transaction_id, &mutations, timing)
            }
            None => tree.write_batch(request.transaction_id, &mutations),
        };
        let result = committed.map_err(|error| {
            halted = matches!(
                error,
                WalTreeError::Wal(WalFileError::CommitUnknown(_) | WalFileError::NeedsReopen)
                    | WalTreeError::Page(FilePageError::NeedsReopen)
                    | WalTreeError::BoundaryUpdateFailed { .. }
                    | WalTreeError::RecoveryRequired { .. }
            );
            WalCommitQueueError::Commit(Arc::new(error))
        });
        let _ = request.reply.send(result);
    }
    halted
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        file_pages::tests::TempFile,
        wal::WalIdentity,
        wal_file::{WalPosition, WalStart},
    };

    const START: WalStart = WalStart {
        identity: WalIdentity {
            database_id: [81; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };

    fn files() -> (TempFile, TempFile) {
        let main = TempFile::new();
        let mut wal = TempFile::new();
        for suffix in [".boundary", ".alternate"] {
            let mut name = wal.path.as_os_str().to_os_string();
            name.push(suffix);
            wal.track_extra(name.into());
        }
        (main, wal)
    }

    fn put(value: &[u8]) -> Vec<WalOwnedMutation> {
        vec![WalOwnedMutation::Insert {
            key: b"key".to_vec(),
            value: value.to_vec(),
        }]
    }

    #[test]
    fn poisoned_admission_refuses_new_work_and_still_shuts_down() {
        let (main, wal) = files();
        let tree = WalTree::create(&main.path, &wal.path, 8, START).unwrap();
        let (queue, worker) = WalCommitQueue::start(tree, 4).unwrap();
        queue
            .write_batch(
                1,
                vec![WalOwnedMutation::Insert {
                    key: b"k".to_vec(),
                    value: b"v".to_vec(),
                }],
            )
            .unwrap();
        let sender = Arc::clone(&queue.sender);
        let _ = thread::spawn(move || {
            let _held = sender.lock().unwrap();
            panic!("poison the admission lock");
        })
        .join();
        assert!(queue.sender.is_poisoned());
        assert!(matches!(
            queue.enqueue(
                2,
                vec![WalOwnedMutation::Insert {
                    key: b"x".to_vec(),
                    value: b"y".to_vec()
                }]
            ),
            Err(WalCommitQueueError::Closed)
        ));
        let tree = worker.shutdown().unwrap();
        assert_eq!(tree.get(b"k").unwrap().unwrap(), b"v");
        assert!(tree.get(b"x").unwrap().is_none());
    }

    #[test]
    fn profiled_queue_cap_preserves_order_and_reports_each_drain() {
        let (main, wal) = files();
        let tree = WalTree::create(&main.path, &wal.path, 8, START).unwrap();
        let (mut queue, receiver) = WalCommitQueue::channel(4);
        queue.group_limit = 1;
        let samples = Arc::new(Mutex::new(Vec::new()));
        let output = Arc::clone(&samples);
        queue.observer = Some(Arc::new(move |sample| output.lock().unwrap().push(sample)));
        let first = queue.enqueue(1, put(b"first")).unwrap();
        let second = queue.enqueue(2, put(b"second")).unwrap();
        let worker = WalCommitWorker::spawn(tree, queue.clone(), receiver).unwrap();
        let tree = worker.shutdown().unwrap();
        assert_eq!(first.wait().unwrap(), [None]);
        assert_eq!(second.wait().unwrap(), [Some(b"first".to_vec())]);
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"second".as_slice())
        );
        let samples = samples.lock().unwrap();
        let requests: Vec<_> = samples.iter().map(|event| event.requests).collect();
        assert_eq!(requests, [1, 1]);
        for (sample, transaction_id) in samples.iter().zip([1, 2]) {
            assert_eq!(sample.first_transaction_id, transaction_id);
            let commit = sample.commit.unwrap();
            assert!(commit.wal_sync.unwrap() <= commit.wal_append.unwrap());
            assert!(commit.journal.is_some() && commit.publication.is_some());
        }
    }

    #[test]
    fn profiled_group_records_three_persistence_phases_and_skips_noops() {
        let (main, wal) = files();
        let tree = WalTree::create(&main.path, &wal.path, 8, START).unwrap();
        let (mut queue, receiver) = WalCommitQueue::channel(4);
        queue.group_limit = 2;
        let samples = Arc::new(Mutex::new(Vec::new()));
        let output = Arc::clone(&samples);
        queue.observer = Some(Arc::new(move |sample| output.lock().unwrap().push(sample)));
        let writes = [
            queue.enqueue(1, put(b"first")).unwrap(),
            queue.enqueue(2, put(b"second")).unwrap(),
            queue.enqueue(3, Vec::new()).unwrap(),
            queue.enqueue(4, Vec::new()).unwrap(),
        ];
        let worker = WalCommitWorker::spawn(tree, queue, receiver).unwrap();
        drop(worker.shutdown().unwrap());
        for receipt in writes {
            receipt.wait().unwrap();
        }
        let samples = samples.lock().unwrap();
        assert_eq!(samples.len(), 2);
        let durable = samples[0].commit.unwrap();
        let phases = durable.staging
            + durable.wal_append.unwrap()
            + durable.journal.unwrap()
            + durable.publication.unwrap();
        assert!(durable.wal_sync.unwrap() <= durable.wal_append.unwrap());
        assert!(phases <= samples[0].service);
        assert!(samples[0].oldest_request >= samples[0].service);
        let noop = samples[1].commit.unwrap();
        assert!(noop.wal_append.is_none());
        assert!(noop.wal_sync.is_none());
        assert!(noop.journal.is_none());
        assert!(noop.publication.is_none());
        assert_eq!(samples[0].first_transaction_id, 1);
        assert_eq!(samples[1].first_transaction_id, 3);
    }

    #[test]
    fn queue_is_bounded_and_drains_accepted_requests_in_order() {
        let (main, wal) = files();
        let tree = WalTree::create(&main.path, &wal.path, 8, START).unwrap();
        let (queue, receiver) = WalCommitQueue::channel(2);
        let first = queue.enqueue(1, put(b"first")).unwrap();
        let second = queue.enqueue(2, put(b"second")).unwrap();
        assert!(matches!(
            queue.enqueue(3, put(b"too many")),
            Err(WalCommitQueueError::Full)
        ));
        let worker = WalCommitWorker::spawn(tree, queue.clone(), receiver).unwrap();
        let mut tree = worker.shutdown().unwrap();

        assert_eq!(first.wait().unwrap(), [None]);
        assert_eq!(second.wait().unwrap(), [Some(b"first".to_vec())]);
        assert!(matches!(
            queue.enqueue(3, put(b"closed")),
            Err(WalCommitQueueError::Closed)
        ));
        assert_eq!(tree.checkpoint().unwrap().unwrap().commit_sequence, 2);
        drop(tree);

        let tree = WalTree::open(&main.path, &wal.path, 8, START).unwrap();
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"second".as_slice())
        );
    }

    #[test]
    fn queue_retries_only_individual_requests_after_group_staging_rejection() {
        let (main, wal) = files();
        let tree = WalTree::create(&main.path, &wal.path, 8, START).unwrap();
        let (queue, receiver) = WalCommitQueue::channel(3);
        let first = queue.enqueue(1, put(b"first")).unwrap();
        let invalid = queue.enqueue(0, put(b"invalid")).unwrap();
        let last = queue.enqueue(2, put(b"last")).unwrap();
        let worker = WalCommitWorker::spawn(tree, queue.clone(), receiver).unwrap();
        let mut tree = worker.shutdown().unwrap();

        assert_eq!(first.wait().unwrap(), [None]);
        assert!(matches!(
            invalid.wait(),
            Err(WalCommitQueueError::Commit(_))
        ));
        assert_eq!(last.wait().unwrap(), [Some(b"first".to_vec())]);
        assert_eq!(tree.checkpoint().unwrap().unwrap().commit_sequence, 2);
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"last".as_slice())
        );
    }

    #[test]
    fn ambiguous_group_stops_queue_and_leaves_queued_work_unattempted() {
        let (main, wal) = files();
        let tree = WalTree::create(&main.path, &wal.path, 8, START).unwrap();
        let (queue, receiver) = WalCommitQueue::channel(MAX_GROUP_COMMITS + 1);
        let first = queue.enqueue(1, put(b"possible prefix")).unwrap();
        let uncertain: Vec<_> = (2..=MAX_GROUP_COMMITS)
            .map(|id| {
                queue
                    .enqueue(id as u64, put(b"must not be retried"))
                    .unwrap()
            })
            .collect();
        let pending = queue
            .enqueue(MAX_GROUP_COMMITS as u64 + 1, put(b"never attempted"))
            .unwrap();

        let tree = run_worker(tree, receiver, queue.clone(), |tree, group, _| {
            assert_eq!(group.len(), MAX_GROUP_COMMITS);
            // Model a WAL failure after only the first complete record made
            // it to storage. No request has been acknowledged by the queue.
            tree.write_batch(group[0].transaction_id, group[0].mutations)
                .unwrap();
            Err(GroupWriteError::Commit(WalTreeError::Wal(
                WalFileError::CommitUnknown(io::Error::other("injected ambiguous group")),
            )))
        });
        for receipt in std::iter::once(first).chain(uncertain) {
            assert!(matches!(
                receipt.wait(),
                Err(WalCommitQueueError::Commit(error))
                    if matches!(*error, WalTreeError::Wal(WalFileError::CommitUnknown(_)))
            ));
        }
        assert!(matches!(pending.wait(), Err(WalCommitQueueError::Closed)));
        assert!(matches!(
            queue.enqueue(99, put(b"closed")),
            Err(WalCommitQueueError::Closed)
        ));
        drop(tree);
        let tree = WalTree::open(&main.path, &wal.path, 8, START).unwrap();
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"possible prefix".as_slice())
        );
    }

    #[test]
    fn lone_request_completes_before_shutdown() {
        let (main, wal) = files();
        let tree = WalTree::create(&main.path, &wal.path, 8, START).unwrap();
        let (queue, worker) = WalCommitQueue::start(tree, 1).unwrap();

        assert_eq!(queue.write_batch(1, put(b"only")).unwrap(), [None]);
        let tree = worker.shutdown().unwrap();
        assert_eq!(
            tree.get(b"key").unwrap().as_deref(),
            Some(b"only".as_slice())
        );
    }
}
