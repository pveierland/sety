// Generate the declaration macro once. Each invocation emits a whole
// family of implementations without recursively walking the width table.
macro_rules! family_widths {
    ($($profile:ident [$($included:ident)*] {
        $($src:ident => [$($wide:ident)*] [$($checked:ident)*];)*
    })*) => {
        #[doc(hidden)]
        #[macro_export]
        macro_rules! __sety_width_pairs {
            ($n:ident Float) => {
                impl ::core::convert::From<$n<::core::primitive::f32>>
                    for $n<::core::primitive::f64>
                {
                    #[inline]
                    fn from(x: $n<::core::primitive::f32>) -> Self {
                        Self::from_core(::core::convert::From::from(x.into_core()))
                    }
                }
            };
            $(
                ($n:ident $profile) => {
                    $($crate::__sety_width_pairs!($n $included);)*
                    $crate::__sety_width_impls!($n { $($src => [$($wide)*] [$($checked)*];)* });
                };
            )*
            $(
                $(
                    $(($n:ident $src $wide) => {
                        $crate::__sety_width_impls!($n { $src => [$wide] []; });
                    };)*
                    $(($n:ident $src $checked) => {
                        $crate::__sety_width_impls!($n { $src => [] [$checked]; });
                    };)*
                )*
            )*
        }
    };
}

// Full groups expand as one block. A subset selects just its directed
// edges. Both routes take the kind of each edge from integer_widths.
#[doc(hidden)]
#[macro_export]
macro_rules! __sety_width_impls {
    ($n:ident { $($src:ident => [$($wide:ident)*] [$($checked:ident)*];)* }) => {
        $(
            $(
                impl ::core::convert::From<$n<::core::primitive::$src>>
                    for $n<::core::primitive::$wide>
                {
                    #[inline]
                    fn from(x: $n<::core::primitive::$src>) -> Self {
                        $n::cast(x)
                    }
                }
            )*
            $(
                impl ::core::convert::TryFrom<$n<::core::primitive::$src>>
                    for $n<::core::primitive::$checked>
                {
                    type Error = $crate::Error;

                    #[inline]
                    fn try_from(
                        x: $n<::core::primitive::$src>,
                    ) -> ::core::result::Result<Self, $crate::Error> {
                        $n::try_cast(x)
                    }
                }
            )*
        )*
    };
}

crate::core::widths::integer_widths!(family_widths);
