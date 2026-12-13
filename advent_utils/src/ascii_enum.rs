#[macro_export]
macro_rules! ascii_enum {
    (enum $t:ident { $($varName:ident = $c:expr),*$(,)? }) => {
        #[derive(strum::FromRepr, derive_more::IsVariant, Copy, Clone, PartialEq, Eq, Hash)]
        #[repr(u8)]
        enum $t {
            $($varName = $c),*
        }

        impl std::fmt::Debug for $t {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", char::from($crate::grid::ToAsciiChar::to_ascii_char(self)))
            }
        }

        impl $crate::grid::ToAsciiChar for $t {
            fn to_ascii_char(&self) -> u8 {
                *self as u8
            }
        }

        impl TryFrom<u8> for $t {
            type Error = String;

            fn try_from(b: u8) -> Result<Self, Self::Error> {
                match b {
                    $(
                        $c => Ok(Self::$varName),
                    )*
                    x => Err(format!("Failed to parse {} as {}", char::from(x), stringify!($t))),
                }
            }
        }
    };
    (pub enum $t:ident { $($varName:ident = $c:expr),*$(,)? }) => {
        #[derive(strum::FromRepr, derive_more::IsVariant, Copy, Clone, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum $t {
            $($varName = $c),*
        }

        impl std::fmt::Debug for $t {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", char::from($crate::grid::ToAsciiChar::to_ascii_char(self)))
            }
        }

        impl $crate::grid::ToAsciiChar for $t {
            fn to_ascii_char(&self) -> u8 {
                *self as u8
            }
        }

        impl TryFrom<u8> for $t {
            type Error = String;

            fn try_from(b: u8) -> Result<Self, Self::Error> {
                match b {
                    $(
                        $c => Ok(Self::$varName),
                    )*
                    x => Err(format!("Failed to parse {} as {}", char::from(x), stringify!($t))),
                }
            }
        }
    }
}
