//! Shares groups of queries among threads, each reading its own database handle.
use std::sync::atomic::{AtomicUsize, Ordering};
use whippy_evidence::{Query, Response};
use crate::{reach::Reach, view::View};

/// Type inference recurses deeper than a spawned thread's default stack allows.
const STACK: usize = 32 * 1024 * 1024;

pub type Group<'a> = Vec<(usize, &'a Query)>;

pub fn answer(
    view: View<'_>,
    reach: &Reach,
    groups: &[Group<'_>],
    threads: usize,
) -> Vec<(usize, Response)> {
    let View { db, vfs, root } = view;
    let next = AtomicUsize::new(0);
    let next = &next;
    std::thread::scope(|scope| {
        let workers = (0..threads.max(1))
            .filter_map(|_| {
                let db = db.clone();
                std::thread::Builder::new()
                    .stack_size(STACK)
                    .spawn_scoped(scope, move || {
                        let view = View { db: &db, vfs, root };
                        let mut replies = Vec::new();
                        let mut cache = crate::view::Cache::default();
                        while let Some(group) = groups.get(next.fetch_add(1, Ordering::Relaxed)) {
                            replies.extend(group.iter().map(|(index, query)| {
                                (*index, view.respond(query, reach, &mut cache))
                            }));
                        }
                        replies
                    })
                    .ok()
            })
            .collect::<Vec<_>>();
        workers
            .into_iter()
            .filter_map(|worker| worker.join().ok())
            .flatten()
            .collect()
    })
}
