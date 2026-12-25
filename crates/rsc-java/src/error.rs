//! Exceptions. Throwing unwinds the stack, as in Java, and "try" is `attempt`.
//!
//! In WebAssembly Rust cannot unwind yet. There the JavaScript around the program throws and catches (web/java.mjs), and
//! what the functions in between own is never dropped. So nothing may throw while it has something borrowed.

use crate::{Java, Object, Str, s};
use std::rc::Rc;

#[derive(Clone, Default)]
pub struct Throwable(Option<Rc<Parts>>);

struct Parts(String, Str, [i32; 2]);

/// How a "try" block ended, if nothing was thrown.
pub enum Flow<T> {
    Next,
    Return(T),
    Break,
    Continue,
}

struct Thrown(String, String, [i32; 2]);

enum Caught {
    Thrown(Thrown),
    /// A panic of Rust's own, with its message.
    Panic(String),
}

fn above(kind: &str) -> &'static str {
    match kind {
        "Throwable" => "",
        "Exception" | "Error" => "Throwable",
        "NumberFormatException" => "IllegalArgumentException",
        "ArrayIndexOutOfBoundsException" | "StringIndexOutOfBoundsException" => "IndexOutOfBoundsException",
        "InputMismatchException" => "NoSuchElementException",
        "IOException" | "PriceMismatchException" | "InterruptedException" | "GameDatabaseException" | "GameNetworkException" => "Exception",
        "RuntimeException" => "Exception",
        _ => "RuntimeException",
    }
}

impl Throwable {
    pub fn new(kind: &str, message: &Str) -> Throwable {
        Throwable::with(kind, message, [0; 2])
    }
    pub fn with(kind: &str, message: &Str, numbers: [i32; 2]) -> Throwable {
        Throwable(Some(Rc::new(Parts(kind.to_string(), message.clone(), numbers))))
    }
    /// What a PriceMismatchException is about.
    pub fn get_desired_price(&self) -> i32 {
        self.parts().2[0]
    }
    pub fn get_effective_price(&self) -> i32 {
        self.parts().2[1]
    }
    fn parts(&self) -> &Parts {
        self.0.as_ref().expect("an exception")
    }
    pub fn is_a(&self, kind: &str) -> bool {
        let mut at = self.parts().0.as_str();
        while !at.is_empty() {
            if at == kind {
                return true;
            }
            at = above(at);
        }
        false
    }
    pub fn get_message(&self) -> Str {
        self.parts().1.clone()
    }
    pub fn print_stack_trace(&self) {}

    /// A panic of Rust's own counts as a RuntimeException.
    fn from_caught(what: Caught) -> Throwable {
        match what {
            Caught::Thrown(t) => Throwable::with(&t.0, &Str::from(t.1), t.2),
            Caught::Panic(message) => Throwable::new("RuntimeException", &Str::from(message)),
        }
    }
}

pub fn throw(what: Throwable) -> ! {
    let Parts(kind, message, numbers) = what.parts();
    raise(Thrown(kind.clone(), if message.is_null() { String::new() } else { message.str().to_string() }, *numbers))
}

pub fn throw_new(kind: &str, message: &str) -> ! {
    raise(Thrown(kind.to_string(), message.to_string(), [0; 2]))
}

pub fn missing(method: &str) -> ! {
    throw_new("AbstractMethodError", method)
}

pub fn attempt<T>(code: impl FnOnce() -> T) -> Result<T, Throwable> {
    catch(code).map_err(Throwable::from_caught)
}

/// Lets go of code that threw in the middle. Without unwinding, it still looks as it did when it last waited, although
/// some of what it owned then is gone, so it must not be dropped.
pub fn abandon<T>(code: T) {
    if cfg!(target_family = "wasm") {
        std::mem::forget(code);
    }
}

#[cfg(not(target_family = "wasm"))]
use unwinding::{catch, raise};
#[cfg(target_family = "wasm")]
use wasm::{catch, raise};

#[cfg(not(target_family = "wasm"))]
mod unwinding {
    use super::{Caught, Thrown};
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

    pub(super) fn raise(what: Thrown) -> ! {
        resume_unwind(Box::new(what))
    }

    pub(super) fn catch<T>(code: impl FnOnce() -> T) -> Result<T, Caught> {
        catch_unwind(AssertUnwindSafe(code)).map_err(|what| match what.downcast::<Thrown>() {
            Ok(thrown) => Caught::Thrown(*thrown),
            Err(what) => {
                let message = what.downcast_ref::<&str>().map(|m| m.to_string()).or_else(|| what.downcast_ref::<String>().cloned());
                Caught::Panic(message.unwrap_or_default())
            }
        })
    }
}

#[cfg(target_family = "wasm")]
mod wasm {
    use super::{Caught, Thrown};
    use std::{
        cell::{Cell, RefCell},
        sync::Once,
    };

    #[link(wasm_import_module = "java")]
    unsafe extern "C" {
        #[link_name = "raise"]
        safe fn raise_in_js() -> !;
        /// Calls `code` with `data`. Says 0 when it returned, 1 when it threw and 2 when it panicked.
        fn attempt(code: extern "C" fn(*mut u8), data: *mut u8) -> i32;
    }

    thread_local! {
        static THROWN: RefCell<Option<Thrown>> = const { RefCell::new(None) };
        static PANIC: RefCell<String> = const { RefCell::new(String::new()) };
        /// How many `catch` there are to go back to.
        static DEEP: Cell<u32> = const { Cell::new(0) };
    }

    pub(super) fn raise(what: Thrown) -> ! {
        THROWN.replace(Some(what));
        raise_in_js()
    }

    struct Try<T, F> {
        code: Option<F>,
        value: Option<T>,
    }

    extern "C" fn run<T, F: FnOnce() -> T>(data: *mut u8) {
        // SAFETY: `catch` gives a pointer to its `Try` of the same types, and does not touch it until this returns.
        let this = unsafe { &mut *data.cast::<Try<T, F>>() };
        this.value = this.code.take().map(|code| code());
    }

    pub(super) fn catch<T, F: FnOnce() -> T>(code: F) -> Result<T, Caught> {
        static LISTEN: Once = Once::new();
        LISTEN.call_once(|| {
            let before = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| if DEEP.get() > 0 { drop(PANIC.replace(info.to_string())) } else { before(info) }));
        });
        let deep = DEEP.replace(DEEP.get() + 1);
        let mut this = Try { code: Some(code), value: None };
        // SAFETY: `run` gets what it expects, and `this` outlives the call.
        let how = unsafe { attempt(run::<T, F>, (&raw mut this).cast()) };
        DEEP.set(deep);
        match (this.value, THROWN.take()) {
            (Some(value), _) if how == 0 => Ok(value),
            (_, Some(thrown)) if how == 1 => Err(Caught::Thrown(thrown)),
            _ => Err(Caught::Panic(PANIC.take())),
        }
    }
}

impl Java for Throwable {
    fn null() -> Self {
        Throwable(None)
    }
    fn is_null(&self) -> bool {
        self.0.is_none()
    }
    fn equals(&self, other: &Self) -> bool {
        matches!((&self.0, &other.0), (Some(a), Some(b)) if Rc::ptr_eq(a, b))
    }
    fn hash_code(&self) -> i32 {
        0
    }
    fn text(&self) -> Str {
        match &self.0 {
            Some(p) => crate::cat!(p.0.as_str(), ": ", p.1),
            None => s("null"),
        }
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}
