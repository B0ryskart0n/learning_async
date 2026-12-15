use std::{
    pin::Pin,
    task::{Context, Poll},
    thread,
    time::{Duration, Instant},
};

pub struct Ready;
impl Future for Ready {
    type Output = String;

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        Poll::Ready("Ready returned".to_owned())
    }
}

#[derive(Default)]
pub struct AlmostReady {
    ready: bool,
}
impl Future for AlmostReady {
    type Output = String;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match self.ready {
            true => Poll::Ready("AlmostReady returned".to_owned()),
            false => {
                // Next time it's going to be ready.
                self.ready = true;
                // Call to `wake()` only after making internal progress.
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        }
    }
}

#[derive(Debug)]
pub struct Sleep {
    duration: Duration,
    pub end_time: Option<Instant>,
}
impl Sleep {
    pub fn new(secs: u64) -> Self {
        Sleep {
            duration: Duration::from_secs(secs),
            end_time: None,
        }
    }
}
impl Future for Sleep {
    type Output = String;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let now = Instant::now();
        match self.end_time {
            None => {
                self.end_time = Some(now + self.duration);

                let waker = cx.waker().clone();
                let duration = self.duration;
                // TODO Spawning a "timer thread" for each future is resource-heavy.
                // Ideally should utilize some semi-global "timers" structure.
                thread::spawn(move || {
                    thread::park_timeout(duration);
                    waker.wake_by_ref();
                });

                Poll::Pending
            }
            Some(end_time) => {
                if now >= end_time {
                    Poll::Ready("Sleep returned".to_owned())
                } else {
                    // No need to schedule waking, assuming that the waker was set up properly in None branch.
                    Poll::Pending
                }
            }
        }
    }
}
