use std::pin::pin;
use std::sync::Arc;
use std::task::Context;
use std::task::Poll;
use std::task::Wake;
use std::task::Waker;
use std::thread;

/// Very naive waiter that loops and polls the given future.
pub fn poll_in_loop<F: Future>(future: F) -> F::Output {
    let mut poll_counter = 0usize;

    let mut cx = Context::from_waker(Waker::noop());
    let mut pinned_future = pin!(future);

    loop {
        poll_counter += 1;
        match pinned_future.as_mut().poll(&mut cx) {
            Poll::Pending => continue,
            Poll::Ready(t) => {
                eprintln!("Future ready after {} polls.", poll_counter);
                return t;
            }
        }
    }
}

struct ThreadWaker(thread::Thread);
impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

pub fn run_single_threaded<F: Future>(future: F) -> F::Output {
    let mut poll_counter = 0usize;

    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut pinned_future = pin!(future);

    loop {
        poll_counter += 1;
        match pinned_future.as_mut().poll(&mut cx) {
            Poll::Pending => thread::park(),
            Poll::Ready(t) => {
                eprintln!("Future yielded after {} polls.", poll_counter);
                return t;
            }
        }
    }
}
