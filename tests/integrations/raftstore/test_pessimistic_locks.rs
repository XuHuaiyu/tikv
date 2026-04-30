// Copyright 2026 TiKV Project Authors. Licensed under Apache-2.0.

use raftstore::store::PeerPessimisticLocks;
use tikv_util::memory::HeapSize;
use txn_types::{Key, LastChange, PessimisticLock};

#[test]
fn test_scan_locks_clone_payload_is_not_reflected_in_lock_table_memory() {
    let make_bytes = |seed: u8, len: usize| vec![seed; len];
    let make_lock = |primary: Vec<u8>| PessimisticLock {
        primary: primary.into_boxed_slice(),
        start_ts: 10.into(),
        ttl: 1000,
        for_update_ts: 10.into(),
        min_commit_ts: 20.into(),
        last_change: LastChange::make_exist(5.into(), 2),
        is_locked_with_conflict: false,
    };

    let mut locks = PeerPessimisticLocks::default();
    let mut pairs = Vec::new();
    for i in 0..64u8 {
        let key = Key::from_raw(&make_bytes(i, 2048));
        let lock = make_lock(make_bytes(i.wrapping_add(1), 4096));
        pairs.push((key, lock));
    }
    locks.insert(pairs, usize::MAX, usize::MAX).unwrap();

    let accounted_before = locks.memory_size;
    let (scanned, has_more) = locks.scan_locks(None, None, |_, _| true, 0);
    assert!(!has_more);
    assert_eq!(scanned.len(), 64);

    let cloned_payload: usize = scanned
        .iter()
        .map(|(key, lock)| key.as_encoded().len() + lock.approximate_heap_size())
        .sum();
    assert!(
        cloned_payload >= 64 * (2048 + 4096),
        "scan_locks should clone a large payload for this workload shape"
    );
    assert_eq!(
        locks.memory_size, accounted_before,
        "the returned clone payload is not reflected in the lock table accounting"
    );
}
