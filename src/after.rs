//! Work after the answer: a mail started once the answer is on its way, so
//! the answer never waits on the mail service, and work a request awaits
//! that must outlive a dropped request (an avatar's save, an account's
//! deletion, `uploads::in_turn`), each in a task of its own in the
//! request's log span, and waited for when the server stops (the nightly
//! restart, a deploy) for at most [`WITHIN`], where until 2026-12-08 the
//! process ended under it (Tokio's shutdown guide: a `TaskTracker`,
//! closed, then waited for). As an islands app on this stack does it.

use std::{future::Future, sync::LazyLock, time::Duration};

use loco_rs::{Result, app::AppContext, config::WorkerMode};
use tokio::task::JoinHandle;
use tokio_util::task::TaskTracker;
use tracing::Instrument;

/// How long a stop waits for the work still running: past a mail's limit
/// (5 s, `mailers::auth`'s `SEND_LIMIT`), within the units' 135 s to stop
/// (`TimeoutStopSec`, docs/production.md) after the longest upload's
/// 110 s.
pub const WITHIN: Duration = Duration::from_secs(15);

/// The server's one tracker, every task [`spawn`] starts.
static AFTER: LazyLock<After> = LazyLock::new(After::default);

/// `work` in a task of its own, in the request's log span, and waited for
/// by [`wait`] when the server stops: a mail after the answer, and work a
/// request awaits that must finish should the request be dropped.
pub fn spawn<T: Send + 'static>(work: impl Future<Output = T> + Send + 'static) -> JoinHandle<T> {
    AFTER.spawn(work)
}

/// `work` after the answer where the workers run in the background (every
/// deployed config), in a task [`spawn`] starts, a failure logged as
/// `what`; in the foreground (the tests, the `user:create` task), awaited,
/// a failure the caller's. A mail, and a form whose answer must not wait
/// on the database (its time would tell whether an address has an
/// account), go this one way.
///
/// # Errors
/// In the foreground, `work`'s own.
pub async fn answer_first(
    ctx: &AppContext,
    what: &'static str,
    work: impl Future<Output = Result<()>> + Send + 'static,
) -> Result<()> {
    if matches!(ctx.config.workers.mode, WorkerMode::ForegroundBlocking) {
        return work.await;
    }
    spawn(async move {
        if let Err(e) = work.await {
            tracing::warn!(error = %e, "{what}");
        }
    });
    Ok(())
}

/// The work [`spawn`] started waited for, at most `within`; what is still
/// running then is cut off with the process, its count logged. A cut
/// task's blocking work (`spawn_blocking`, a picture's encoder) still runs
/// to its end, the runtime waiting for it, and its result is dropped.
pub async fn wait(within: Duration) {
    AFTER.wait(within).await;
}

/// A tracker of its own, so a test waits for its own tasks alone.
#[derive(Default)]
struct After {
    tracker: TaskTracker,
}

/// How a stop's wait ended.
#[derive(Debug, PartialEq, Eq)]
enum Waited {
    /// Every task finished, this many still running when the wait began.
    Finished(usize),
    /// This many still running at the limit.
    Cut(usize),
}

impl After {
    fn spawn<T: Send + 'static>(
        &self,
        work: impl Future<Output = T> + Send + 'static,
    ) -> JoinHandle<T> {
        self.tracker
            .spawn(work.instrument(tracing::Span::current()))
    }

    async fn wait(&self, within: Duration) -> Waited {
        self.tracker.close();
        let running = self.tracker.len();
        let finished = tokio::time::timeout(within, self.tracker.wait()).await;
        if finished.is_ok() {
            tracing::info!(running, "shutdown: the work after the answers finished");
            Waited::Finished(running)
        } else {
            let cut = self.tracker.len();
            tracing::warn!(cut, ?within, "shutdown: work after the answers cut off");
            Waited::Cut(cut)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

    use super::*;

    const LONG: Duration = Duration::from_secs(5);

    #[tokio::test]
    async fn a_stop_waits_for_the_work_still_running() {
        let after = After::default();
        let done = Arc::new(AtomicBool::new(false));
        let marked = Arc::clone(&done);
        after.spawn(async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            marked.store(true, Ordering::SeqCst);
        });
        assert_eq!(after.wait(LONG).await, Waited::Finished(1));
        assert!(done.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn a_stop_with_nothing_running_ends_at_once() {
        let after = After::default();
        assert_eq!(after.wait(LONG).await, Waited::Finished(0));
    }

    #[tokio::test]
    async fn work_that_hangs_is_cut_at_the_limit() {
        let after = After::default();
        after.spawn(std::future::pending::<()>());
        assert_eq!(after.wait(Duration::from_millis(100)).await, Waited::Cut(1));
    }

    #[tokio::test]
    async fn awaited_work_hands_its_answer_back() {
        let after = After::default();
        let answer = after.spawn(async { 7 }).await.expect("the task");
        assert_eq!(answer, 7);
        assert_eq!(after.wait(LONG).await, Waited::Finished(0));
    }
}
