use crate::{trading::MiddlewareManager, NonceAccount};
use parking_lot::Mutex;
use solana_sdk::pubkey::Pubkey;

#[derive(Default)]
struct State {
    minimum: u64,
    version: Option<(u64, u64)>,
    counter: Option<u64>,
    busy: bool,
}

/// Share one pool per wallet and program across order producers.
pub struct ProgramNoncePool(Vec<(NonceAccount, Mutex<State>)>);

impl ProgramNoncePool {
    /// Precompute PDAs for lanes 0..count. All start unavailable.
    pub fn new(program: Pubkey, authority: Pubkey, count: usize) -> Self {
        Self(
            (0..count)
                .map(|i| (NonceAccount::new(program, authority, i as u64), Mutex::default()))
                .collect(),
        )
    }

    pub fn accounts(&self) -> impl Iterator<Item = NonceAccount> + '_ {
        self.0.iter().map(|(a, _)| *a)
    }

    /// Feed validated snapshots from one ordered stream. None marks a tombstone
    /// or malformed account. A newer slot can legitimately roll the counter back.
    pub fn update(&self, pda: Pubkey, slot: u64, write_version: u64, counter: Option<u64>) -> bool {
        let Some((_, state)) = self.0.iter().find(|(a, _)| a.address() == pda) else {
            return false;
        };
        let mut s = state.lock();
        let version = (slot, write_version);
        if s.version.is_some_and(|v| v >= version) {
            return false;
        }
        s.version = Some(version);
        s.counter = counter.filter(|&n| n != u64::MAX && n >= s.minimum);
        true
    }

    /// Stop ingestion and discard queued old events before switching streams.
    /// Pending orders keep their reservations across the gap.
    pub fn invalidate(&self) {
        for (_, state) in &self.0 {
            let mut s = state.lock();
            s.version = None;
            s.counter = None;
        }
    }

    /// Nonblocking. Skip lanes being updated or already reserved.
    pub fn try_acquire(&self) -> Option<ProgramNonceLease<'_>> {
        self.0.iter().find_map(|(account, state)| {
            let mut s = state.try_lock()?;
            let expected = s.counter?;
            if s.busy {
                return None;
            }
            s.busy = true;
            Some(ProgramNonceLease { account: *account, expected, state })
        })
    }
}

/// One logical order, including all its retries. Dropping without settlement
/// leaves the lane busy to prevent reuse after an ambiguous send.
#[must_use]
pub struct ProgramNonceLease<'a> {
    account: NonceAccount,
    expected: u64,
    state: &'a Mutex<State>,
}

impl ProgramNonceLease<'_> {
    pub fn account(&self) -> NonceAccount {
        self.account
    }
    pub fn expected(&self) -> u64 {
        self.expected
    }
    pub fn bind(&self, manager: MiddlewareManager) -> MiddlewareManager {
        manager.with_program_nonce(self.account, self.expected)
    }
    /// Only for an unsent order or after all variants have expired without landing.
    pub fn cancel_unlanded(self) {
        self.state.lock().busy = false
    }
    /// Call after confirming success. A stale snapshot cannot reopen this lane.
    pub fn confirmed(self) {
        let mut s = self.state.lock();
        s.minimum = self.expected + 1;
        if s.counter.is_some_and(|n| n <= self.expected) {
            s.counter = None
        }
        s.busy = false;
    }
}

#[test]
fn reservations_survive_gaps_and_reject_stale_snapshots() {
    let pool = ProgramNoncePool::new(Pubkey::new_unique(), Pubkey::new_unique(), 1);
    let key = pool.accounts().next().unwrap().address();
    assert!(pool.try_acquire().is_none());
    pool.update(key, 5, 7, Some(0));
    assert!(!pool.update(key, 5, 6, Some(1)));
    let lease = pool.try_acquire().unwrap();
    pool.invalidate();
    pool.update(key, 6, 1, Some(0));
    assert!(pool.try_acquire().is_none());
    lease.confirmed();
    pool.update(key, 7, 1, Some(0));
    assert!(pool.try_acquire().is_none());
    pool.update(key, 8, 2, Some(1));
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..8).map(|_| scope.spawn(|| pool.try_acquire())).collect();
        let mut leases: Vec<_> = workers.into_iter().filter_map(|w| w.join().unwrap()).collect();
        assert_eq!(leases.len(), 1);
        leases.pop().unwrap().cancel_unlanded();
    });
    assert_eq!(pool.try_acquire().unwrap().expected(), 1);
}
