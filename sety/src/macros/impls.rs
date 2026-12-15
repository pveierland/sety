// Keep unstable syntax out of downstream builds unless sety selected it.
#[cfg(sety_nightly)]
#[doc(hidden)]
#[macro_export]
macro_rules! __sety_impl {
    ($($tokens:tt)*) => { const impl $($tokens)* };
}

#[cfg(not(sety_nightly))]
#[doc(hidden)]
#[macro_export]
macro_rules! __sety_impl {
    ($($tokens:tt)*) => { impl $($tokens)* };
}
