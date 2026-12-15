// Expand experimental syntax only on compilers that accept it.
macro_rules! conditional {
    ($name:ident) => {
        #[cfg(sety_nightly)]
        $name!([const] [[const]]);
        #[cfg(not(sety_nightly))]
        $name!([] []);
    };
}

pub(super) use conditional;
