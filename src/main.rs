#![allow(unused_imports)]

use learning_async::basic_futures::AlmostReady;
use learning_async::basic_futures::Ready;
use learning_async::combinators::and;
use learning_async::combinators::or;
use learning_async::executor::poll_in_loop;

fn main() {
    poll_in_loop(and(
        AlmostReady::default(),
        or(Ready, AlmostReady::default()),
    ));
}
