#[macro_export]
macro_rules! solutions {
    ($callback:ident) => {
        $callback! {
            year2026 => day01 day02
        }
    };
}

/// Declares `pub mod yearNNNN { pub mod dayNN; ... }` for every entry.
macro_rules! library {
    ($($year:ident => $($day:ident)*),* $(,)?) => {
        $(pub mod $year {
            $(pub mod $day;)*
        })*
    };
}

solutions!(library);