#[macro_export]
macro_rules! common_fmt {
    ([$target:ty] $(-> $lifetime: lifetime)?, $f: ident, $self: ident, $fmt: block) => {
        impl $(<$lifetime>)? Debug for $target {
            fn fmt(&$self, $f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                $fmt
            }
        }

        impl $(<$lifetime>)? Display for $target {
            fn fmt(&$self, $f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                $fmt
            }
        }
    };
}
