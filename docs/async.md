# Async work

Tokio's tools, each for its job, and where the starter uses each: the
reference a new handler, model or task is written from, and the review's
async pass checks against (`.claude/review.md`, pass 9). As an islands app
on this stack keeps its own (2026-10-10, 2026-10-23).

## Which tool

| The work | The tool | Here |
|---|---|---|
| A few queries that wait for no other | `tokio::try_join!` | none yet. The one candidate: the account page's sessions and avatar (`src/controllers/account.rs`), two reads in a row; a join earns its place on a page measured slow |
| The same, where no branch can fail | `tokio::join!` | none yet |
| As many as a list holds, all wanted | `futures::future::join_all`, or a `JoinSet` where they should run as tasks | none yet |
| CPU work: a hash, an encoder, a parse of megabytes | `tokio::task::spawn_blocking`, under a cap, its permit moved into the task | the avatar's decode and encode (`uploads::make_avatar`); Argon2 (`hashing::run_under`). Guarded: `every_blocking_work_is_capped_one_way` (`tests/one_job.rs`) |
| Argon2, a hash or a check | `hashing::hash`, `verify`, `verify_dummy` | every password, four at once at most |
| A scarce resource capped | `tokio::sync::Semaphore` | Argon2's four permits (`PERMITS`, `src/hashing.rs`); the uploads' four places (`PLACES`, `src/uploads.rs`) |
| One at a time, whatever the number of requests | `tokio::sync::Mutex` | an avatar's file and row swapped in turn (`TURN`, `uploads::in_turn`) |
| Writes that belong together | one `sql::write` transaction (`BEGIN IMMEDIATE`) | every write of the app's own (`src/sql.rs`) |
| Work that runs beside the server from its start | `tokio::spawn` | the nightly restart (`maintenance.rs`), the rate limiter's sweep (`rate_limit.rs`), the SMTP login check (`deploy_checks.rs`) |
| Work that must finish whatever happens to the request, or after the answer | `after::spawn`, in the request's span, waited for at a stop for 15 s at most (`src/after.rs`) | `uploads::in_turn`: an avatar's file and row, an account's deletion with its file; every mail (`AuthMailer`'s `send`, in the workers' background mode). Guarded: `work_after_the_answer_is_waited_for_at_a_stop` (`tests/one_job.rs`) |
| Anything outside the process | `tokio::time::timeout` | every request 15 s (`config/*.yaml`, `timeout_request`), an upload 110 s (`settings.uploads.upload_seconds`, `src/middleware/timeout.rs`), a mail 5 s (`SEND_LIMIT`, `src/mailers/auth.rs`) |
| The first of several to finish | `tokio::select!` | none yet; a `timeout` where one side is a clock |
| A data-parallel loop over a big slice | `rayon`, only inside `spawn_blocking` | none: not a dependency |

## How

```rust
// Two queries at once, each on a connection of its own.
let (browsers, avatar) = tokio::try_join!(Session::browsers(pool, id), avatars::of(pool, id))?;

// CPU work beside a query: the task's own error flattened into the branch's.
let (made, row) = tokio::try_join!(
    async { Ok::<_, Error>(spawn_blocking(move || encode(&bytes)).await??) },
    find(pool, id),
)?;

// Work after the answer, in the request's log span, waited for at a stop.
after::spawn(async move { send(&ctx, user).await });
```

## Gotchas

- **`try_join!` on one connection runs nothing at once.** Two queries in one transaction share it and wait in turn; at once means the pool, each its own.
- **SQLite has one writer.** Reads run at once, writes queue on the busy timeout; several writes go in one `sql::write` transaction, never side by side.
- **A dropped `spawn_blocking` keeps running.** A request cut off leaves its thread working to the end: the permit goes into the task with the work (`hashing::run_under`), so the cap holds.
- **A `spawn_blocking` inside `try_join!` fails twice:** its `JoinError` and the work's own error. Flatten them in the branch, never `.unwrap()`.
- **Nothing blocks an async thread.** No `std::fs`, `std::thread::sleep` or `std::sync::Mutex` held long in a handler: the worker thread stalls and every request on it waits. Files go through `tokio::fs`, a sleep is `tokio::time::sleep`, a lock held across an `.await` is a `tokio::sync::Mutex`. Reads at boot (`src/assets.rs`) are fine.
- **A task's span is not inherited.** `tokio::spawn` without `.instrument(tracing::Span::current())` logs without the request's id; `after::spawn` carries it.
- **A stop waits 15 s for the work after the answer.** The nightly restart and a deploy let the requests finish, then wait for `after::spawn`'s tasks (`App::serve`); the units' `TimeoutStopSec=135` covers the longest upload and that wait. A command line task's own end does not wait: `user:create` sends in the foreground.
- **A mail gets 5 s.** lettre's own limit is 60 s; `SEND_LIMIT` counts a slower mail as not sent, so a hanging SMTP server holds no task past a stop's wait.
