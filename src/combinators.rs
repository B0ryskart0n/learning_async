use std::{
    pin::Pin,
    task::{Context, Poll},
};

/// Biased towards F1
pub fn and<F1: Future, F2: Future>(
    f1: F1,
    f2: F2,
) -> impl Future<Output = Both<F1::Output, F2::Output>> {
    And {
        f1: f1,
        f1_return: None,
        f2: f2,
        f2_return: None,
        already_returned: false,
    }
}
struct And<F1: Future, F2: Future> {
    f1: F1,
    f1_return: Option<F1::Output>,
    f2: F2,
    f2_return: Option<F2::Output>,
    already_returned: bool,
}
impl<F1: Future, F2: Future> And<F1, F2> {
    fn f1(self: Pin<&mut Self>) -> Pin<&mut F1> {
        // SAFETY: Inner *structurally pinned* future.
        unsafe { self.map_unchecked_mut(|f| &mut f.f1) }
    }
    fn f2(self: Pin<&mut Self>) -> Pin<&mut F2> {
        // SAFETY: Inner *structurally pinned* future.
        unsafe { self.map_unchecked_mut(|f| &mut f.f2) }
    }
    fn f1_return(self: Pin<&mut Self>) -> &mut Option<F1::Output> {
        // SAFETY: NOT a structurally pinned field.
        unsafe { &mut self.get_unchecked_mut().f1_return }
    }
    fn f2_return(self: Pin<&mut Self>) -> &mut Option<F2::Output> {
        // SAFETY: NOT a structurally pinned field.
        unsafe { &mut self.get_unchecked_mut().f2_return }
    }
    fn already_returned(self: Pin<&mut Self>) -> &mut bool {
        // SAFETY: NOT a structurally pinned field.
        unsafe { &mut self.get_unchecked_mut().already_returned }
    }
}
impl<F1: Future, F2: Future> Future for And<F1, F2> {
    type Output = Both<F1::Output, F2::Output>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // Prevent the executor from polling the underlying futures again, which could panic.
        if self.already_returned {
            return Poll::Pending;
        }

        if self.f1_return.is_none() {
            if let Poll::Ready(a) = self.as_mut().f1().poll(cx) {
                *self.as_mut().f1_return() = Some(a);
            }
        }

        if self.f2_return.is_none() {
            if let Poll::Ready(b) = self.as_mut().f2().poll(cx) {
                *self.as_mut().f2_return() = Some(b);
            }
        }

        if self.f1_return.is_some() && self.f2_return.is_some() {
            *self.as_mut().already_returned() = true;
            // It's safe to move the `Option`s out of the `And` because it's not going to be used again.
            // Unwrapping is safe because of the if condition we are in.
            Poll::Ready(Both(
                self.as_mut().f1_return().take().unwrap(),
                self.as_mut().f2_return().take().unwrap(),
            ))
        } else {
            Poll::Pending
        }
    }
}

/// Biased towards F1
pub fn or<F1: Future, F2: Future>(
    f1: F1,
    f2: F2,
) -> impl Future<Output = Either<F1::Output, F2::Output>> {
    Or {
        f1: f1,
        f2: f2,
        already_returned: false,
    }
}
struct Or<F1: Future, F2: Future> {
    f1: F1,
    f2: F2,
    already_returned: bool,
}
impl<F1: Future, F2: Future> Or<F1, F2> {
    fn pinned_f1(self: Pin<&mut Self>) -> Pin<&mut F1> {
        // SAFETY: Trivial access to the inner *structurally pinned* field.
        unsafe { self.map_unchecked_mut(|or| &mut or.f1) }
    }
    fn pinned_f2(self: Pin<&mut Self>) -> Pin<&mut F2> {
        // SAFETY: Trivial access to the inner *structurally pinned* field.
        unsafe { self.map_unchecked_mut(|or| &mut or.f2) }
    }
    fn mut_already_returned(self: Pin<&mut Self>) -> &mut bool {
        // SAFETY: Handing out the reference to a field that is NOT structurally pinned.
        unsafe { &mut self.get_unchecked_mut().already_returned }
    }
}
impl<F1: Future, F2: Future> Future for Or<F1, F2> {
    type Output = Either<F1::Output, F2::Output>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        if self.already_returned {
            return Poll::Pending;
        }

        let result = match self.as_mut().pinned_f1().poll(cx) {
            Poll::Ready(a) => Poll::Ready(Either::Left(a)),
            Poll::Pending => match self.as_mut().pinned_f2().poll(cx) {
                Poll::Ready(b) => Poll::Ready(Either::Right(b)),
                Poll::Pending => Poll::Pending,
            },
        };

        // Prevent the executor from polling the underlying futures again, which could panic.
        if matches!(result, Poll::Ready(_)) {
            *self.mut_already_returned() = true;
        };

        return result;
    }
}

#[derive(Debug)]
pub enum Either<A, B> {
    Left(A),
    Right(B),
}
#[derive(Debug)]
pub struct Both<A, B>(A, B);
