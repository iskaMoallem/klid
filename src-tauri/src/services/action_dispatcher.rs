use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::thread;

use crate::domain::ShortcutId;

pub struct ActionDispatcher {
    requests: Sender<ShortcutId>,
    is_busy: Arc<AtomicBool>,
}

impl ActionDispatcher {
    pub fn new(execute: impl Fn(ShortcutId) + Send + 'static) -> Self {
        let (requests, received) = mpsc::channel::<ShortcutId>();
        let is_busy = Arc::new(AtomicBool::new(false));
        let worker_is_busy = is_busy.clone();
        thread::spawn(move || {
            for shortcut_id in received {
                execute(shortcut_id);
                worker_is_busy.store(false, Ordering::Release);
            }
        });
        Self { requests, is_busy }
    }

    pub fn try_submit(&self, shortcut_id: ShortcutId) -> bool {
        if self
            .is_busy
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return false;
        }
        if self.requests.send(shortcut_id).is_err() {
            self.is_busy.store(false, Ordering::Release);
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    use super::ActionDispatcher;
    use crate::domain::ShortcutId;

    const PATIENCE: Duration = Duration::from_secs(5);

    fn submit_when_idle(dispatcher: &ActionDispatcher, shortcut_id: ShortcutId) {
        let deadline = Instant::now() + PATIENCE;
        while !dispatcher.try_submit(shortcut_id) {
            assert!(Instant::now() < deadline, "the dispatcher stayed busy");
            thread::yield_now();
        }
    }

    #[test]
    fn a_press_while_an_action_runs_is_ignored() {
        let (started, started_received) = mpsc::channel();
        let (release, release_received) = mpsc::channel::<()>();
        let (finished, finished_received) = mpsc::channel();
        let dispatcher = ActionDispatcher::new(move |shortcut_id| {
            started.send(shortcut_id).unwrap();
            release_received.recv().unwrap();
            finished.send(shortcut_id).unwrap();
        });
        let first = ShortcutId::generate();
        let second = ShortcutId::generate();

        assert!(dispatcher.try_submit(first));
        assert_eq!(started_received.recv_timeout(PATIENCE).unwrap(), first);
        assert!(!dispatcher.try_submit(second));
        release.send(()).unwrap();

        assert_eq!(finished_received.recv_timeout(PATIENCE).unwrap(), first);
        assert!(finished_received.try_recv().is_err());
    }

    #[test]
    fn the_next_press_runs_once_the_action_has_finished() {
        let (finished, finished_received) = mpsc::channel();
        let dispatcher = ActionDispatcher::new(move |shortcut_id| {
            finished.send(shortcut_id).unwrap();
        });
        let first = ShortcutId::generate();
        let second = ShortcutId::generate();

        submit_when_idle(&dispatcher, first);
        assert_eq!(finished_received.recv_timeout(PATIENCE).unwrap(), first);
        submit_when_idle(&dispatcher, second);

        assert_eq!(finished_received.recv_timeout(PATIENCE).unwrap(), second);
    }
}
