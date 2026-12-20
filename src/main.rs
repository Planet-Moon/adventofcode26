mod days;
mod helpers;

fn main() {
    #[cfg(feature = "day01")]
    {
        use crate::days::day_01::{day_01_1, day_01_2};

        day_01_1();
        day_01_2();
    }
    #[cfg(feature = "day02")]
    {
        use crate::days::day_02::{day_02_1, day_02_2};

        day_02_1();
        day_02_2();
    }
    #[cfg(feature = "day03")]
    {
        use crate::days::day_03::{day_03_1, day_03_2};

        day_03_1();
        day_03_2();
    }
    #[cfg(feature = "day04")]
    {
        use crate::days::day_04::{day_04_1, day_04_2};

        day_04_1();
        day_04_2();
    }
    #[cfg(feature = "day05")]
    {
        use crate::days::day_05::{day_05_1, day_05_2};

        day_05_1();
        day_05_2();
    }
    #[cfg(feature = "day06")]
    {
        use crate::days::day_06::{day_06_1, day_06_2};

        day_06_1();
        day_06_2();
    }
}
