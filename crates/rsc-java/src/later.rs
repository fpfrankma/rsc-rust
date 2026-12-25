//! Code that waits for a later tick.

use crate::{Throwable, abandon, attempt};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

pub type Later<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

/// Goes on with the code until it is done or waits.
pub fn go_on<T>(code: &mut Later<'_, T>) -> Option<T> {
    match code.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => Some(value),
        Poll::Pending => None,
    }
}

/// Runs code that could wait in a script, where no script is running and it therefore cannot.
pub fn at_once<T>(mut code: Later<'_, T>) -> T {
    go_on(&mut code).expect("nothing to wait for outside a script")
}

/// Lets go of the thread until the next time the code is asked to go on.
pub async fn pause() {
    let mut waited = false;
    std::future::poll_fn(move |_| if std::mem::replace(&mut waited, true) { Poll::Ready(()) } else { Poll::Pending }).await
}

/// "try" around code that waits.
pub async fn attempt_later<T>(code: impl Future<Output = T>) -> Result<T, Throwable> {
    let mut code = Some(Box::pin(code));
    std::future::poll_fn(move |cx| {
        let going = code.as_mut().expect("not over yet");
        match attempt(|| going.as_mut().poll(cx)) {
            Ok(Poll::Ready(value)) => Poll::Ready(Ok(value)),
            Ok(Poll::Pending) => Poll::Pending,
            Err(what) => {
                abandon(code.take());
                Poll::Ready(Err(what))
            }
        }
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cat, s, throw_new};
    use std::cell::RefCell;

    #[test]
    fn exceptions_are_caught() {
        for _ in 0..1000 {
            let caught = attempt(|| attempt(|| throw_new("IOException", "inner")).map_err(|e| crate::throw_new("RuntimeException", cat!(e.get_message(), " outer").str())));
            let caught: Throwable = caught.map(|_: Result<(), ()>| ()).unwrap_err();
            assert!(caught.is_a("RuntimeException") && !caught.is_a("IOException"));
            assert_eq!(caught.get_message().str(), "inner outer");
        }
        assert_eq!(attempt(|| 5).ok(), Some(5));
    }

    #[test]
    #[cfg_attr(target_family = "wasm", ignore = "works, but the program that runs tests cannot end after a panic")]
    fn panics_are_caught() {
        let nothing: Vec<i32> = Vec::new();
        let caught = attempt(|| nothing[std::hint::black_box(3)]).unwrap_err();
        assert!(caught.is_a("RuntimeException"));
        assert!(caught.get_message().str().contains("index out of bounds"), "{}", caught.get_message().str());
    }

    #[test]
    fn code_that_waits_can_throw() {
        let seen = RefCell::new(Vec::new());
        let see = |what: &str| seen.borrow_mut().push(what.to_string());
        let mut code: Later<'_, i32> = Box::pin(async {
            let owned = s("kept while waiting");
            let result: Result<i32, _> = attempt_later(async {
                let inner = owned.clone();
                see("begins");
                pause().await;
                see(inner.str());
                drop(inner);
                throw_new("IllegalStateException", "after waiting")
            })
            .await;
            see(result.unwrap_err().get_message().str());
            pause().await;
            see(owned.str());
            7
        });
        assert_eq!(go_on(&mut code), None);
        assert_eq!(go_on(&mut code), None);
        assert_eq!(go_on(&mut code), Some(7));
        assert_eq!(*seen.borrow(), ["begins", "kept while waiting", "after waiting", "kept while waiting"]);
    }
}
