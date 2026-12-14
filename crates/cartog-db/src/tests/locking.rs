//! Write-lock waiting: IMMEDIATE transactions and the long `rag index` wait.

use crate::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

// ── Write-transaction lock waiting ──
//
// A DEFERRED transaction that reads and then writes gets SQLITE_BUSY at the
// first write without consulting busy_timeout. Against a write lock held for
// the whole test, a transaction that waits fails only after its timeout; one
// that aborts fails at once.

const SHORT_BUSY_TIMEOUT_MS: u64 = 300;

/// Hold a write lock on `db_path`, run a read-then-write indexing transaction
/// on `db`, and return how long it took to fail plus the error.
fn index_tx_against_held_lock(
    db: &Database,
    db_path: &std::path::Path,
) -> (std::time::Duration, anyhow::Error) {
    db.conn
        .execute_batch(&format!("PRAGMA busy_timeout={SHORT_BUSY_TIMEOUT_MS};"))
        .unwrap();
    let holder = Connection::open(db_path).unwrap();
    holder
        .execute_batch("BEGIN IMMEDIATE; INSERT INTO metadata (key, value) VALUES ('held', '1');")
        .unwrap();

    let start = std::time::Instant::now();
    let res = (|| -> Result<()> {
        let tx = db.begin_indexing_tx()?;
        db.get_symbol_hashes_for_file("src/a.py")?;
        db.set_metadata("written", "1")?;
        tx.commit()?;
        Ok(())
    })();
    let elapsed = start.elapsed();
    holder.execute_batch("ROLLBACK;").unwrap();
    (
        elapsed,
        res.expect_err("the write must fail while the lock is held"),
    )
}

#[test]
fn indexing_tx_waits_for_a_held_write_lock_instead_of_failing_at_once() {
    let tmp = tempfile::tempdir().unwrap();
    let db_path = tmp.path().join("locked.db");
    let db = Database::open(&db_path, DEFAULT_EMBEDDING_DIM).unwrap();

    let (elapsed, _) = index_tx_against_held_lock(&db, &db_path);

    assert!(
        elapsed >= std::time::Duration::from_millis(SHORT_BUSY_TIMEOUT_MS - 50),
        "a read-then-write indexing tx must wait out busy_timeout ({SHORT_BUSY_TIMEOUT_MS} ms), \
         not abort at its first write; failed after {elapsed:?}"
    );
}

#[test]
fn promoted_writer_indexing_tx_also_waits_for_a_held_write_lock() {
    let tmp = tempfile::tempdir().unwrap();
    let db_path = tmp.path().join("locked.db");
    drop(Database::open(&db_path, DEFAULT_EMBEDDING_DIM).unwrap());
    let db = Database::open_existing_rw(&db_path).unwrap();

    let (elapsed, _) = index_tx_against_held_lock(&db, &db_path);

    assert!(
        elapsed >= std::time::Duration::from_millis(SHORT_BUSY_TIMEOUT_MS - 50),
        "open_existing_rw must configure the same waiting write tx as open; \
         failed after {elapsed:?}"
    );
}

#[test]
fn indexing_tx_lock_timeout_error_names_the_db_and_the_held_lock() {
    let tmp = tempfile::tempdir().unwrap();
    let db_path = tmp.path().join("locked.db");
    let db = Database::open(&db_path, DEFAULT_EMBEDDING_DIM).unwrap();

    let (_, err) = index_tx_against_held_lock(&db, &db_path);

    let msg = format!("{err:#}");
    assert!(
        msg.contains("locked.db") && msg.contains("another process held the write lock"),
        "lock-timeout error must name the DB and the cause, got: {msg}"
    );
}

// ── `wait_for_writers`: one budget per connection ──
//
// The floor is 100 ms here (production: BUSY_TIMEOUT_MS) so each test stays
// under a second. The handler polls in 100 ms slices.

const BUDGET: Duration = Duration::from_millis(600);
const FLOOR: Duration = Duration::from_millis(100);

fn hold_write_lock(db_path: &std::path::Path) -> Connection {
    let holder = Connection::open(db_path).unwrap();
    holder
        .execute_batch("BEGIN IMMEDIATE; INSERT INTO metadata (key, value) VALUES ('held', '1');")
        .unwrap();
    holder
}

/// Try one write against a lock held for the whole attempt; return how long
/// it took to fail.
fn time_blocked_write(db: &Database, db_path: &std::path::Path) -> Duration {
    let holder = hold_write_lock(db_path);
    let start = Instant::now();
    let res = db.begin_indexing_tx().map(drop);
    let elapsed = start.elapsed();
    holder.execute_batch("ROLLBACK;").unwrap();
    assert!(res.is_err(), "the write must fail while the lock is held");
    elapsed
}

fn db_waiting_with(
    budget: Duration,
    on_wait: impl FnOnce() + Send + 'static,
) -> (tempfile::TempDir, std::path::PathBuf, Database) {
    let tmp = tempfile::tempdir().unwrap();
    let db_path = tmp.path().join("locked.db");
    let mut db = Database::open(&db_path, DEFAULT_EMBEDDING_DIM).unwrap();
    db.install_wait_handler(budget, FLOOR, || false, on_wait)
        .unwrap();
    (tmp, db_path, db)
}

#[test]
fn wait_for_writers_extends_the_first_wait_to_the_budget() {
    let (_tmp, db_path, db) = db_waiting_with(BUDGET, || {});

    let elapsed = time_blocked_write(&db, &db_path);

    assert!(
        elapsed >= BUDGET - Duration::from_millis(50),
        "the first wait must last the whole {BUDGET:?} budget, not the {FLOOR:?} floor; \
         failed after {elapsed:?}"
    );
}

#[test]
fn wait_for_writers_spends_one_budget_across_waits() {
    let (_tmp, db_path, db) = db_waiting_with(BUDGET, || {});
    time_blocked_write(&db, &db_path);

    let second = time_blocked_write(&db, &db_path);

    // A spent budget leaves the 100 ms floor; a per-wait budget would give 600 ms again.
    assert!(
        second < BUDGET / 2,
        "after the first wait spent the {BUDGET:?} budget, the next wait must fall back to the \
         {FLOOR:?} floor; it lasted {second:?}"
    );
}

#[test]
fn wait_for_writers_reports_only_the_first_wait() {
    let waits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&waits);
    let (_tmp, db_path, db) = db_waiting_with(BUDGET, move || {
        counter.fetch_add(1, Ordering::SeqCst);
    });

    time_blocked_write(&db, &db_path);
    time_blocked_write(&db, &db_path);

    assert_eq!(
        waits.load(Ordering::SeqCst),
        1,
        "on_wait must fire once per connection, not once per wait or per retry"
    );
}

#[test]
fn wait_for_writers_gives_up_once_asked_to_stop() {
    let tmp = tempfile::tempdir().unwrap();
    let db_path = tmp.path().join("locked.db");
    let mut db = Database::open(&db_path, DEFAULT_EMBEDDING_DIM).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let probe = Arc::clone(&stop);
    db.wait_for_writers(
        Duration::from_secs(10),
        move || probe.load(Ordering::SeqCst),
        || {},
    )
    .unwrap();
    let setter = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        stop.store(true, Ordering::SeqCst);
    });

    let elapsed = time_blocked_write(&db, &db_path);
    setter.join().unwrap();

    // Stop is raised at 200 ms; ignoring it would wait the full 10 s budget.
    assert!(
        elapsed < Duration::from_secs(2),
        "a stop request must end the wait (raised at 200ms, budget 10s); failed after {elapsed:?}"
    );
}

#[test]
fn wait_for_writers_takes_the_lock_once_the_other_writer_commits() {
    let tmp = tempfile::tempdir().unwrap();
    let db_path = tmp.path().join("locked.db");
    let mut db = Database::open(&db_path, DEFAULT_EMBEDDING_DIM).unwrap();
    db.wait_for_writers(Duration::from_secs(10), || false, || {})
        .unwrap();
    let holder = hold_write_lock(&db_path);
    let release = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        holder.execute_batch("COMMIT;").unwrap();
    });

    let res = db.begin_indexing_tx().and_then(|tx| Ok(tx.commit()?));
    release.join().unwrap();

    assert!(
        res.is_ok(),
        "the waiting writer must proceed after the commit: {res:?}"
    );
}
