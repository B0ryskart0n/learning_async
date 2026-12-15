#![allow(unused_imports)]

use learning_async::basic_futures::AlmostReady;
use learning_async::basic_futures::Ready;
use learning_async::basic_futures::Sleep;
use learning_async::combinators::and;
use learning_async::combinators::or;
use learning_async::executor::poll_in_loop;
use learning_async::executor::run_single_threaded;

fn main() {
    run_single_threaded(and(Sleep::new(3), or(Ready, AlmostReady::default())));
}
