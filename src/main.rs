mod days;
mod helpers;

#[cfg(feature = "day01")]
use crate::days::day_01::{day_01_1, day_01_2};
#[cfg(feature = "day02")]
use crate::days::day_02::{day_02_1, day_02_2};
#[cfg(feature = "day03")]
use crate::days::day_03::{day_03_1, day_03_2};

fn main() {
    #[cfg(feature = "day01")]
    {
        day_01_1();
        day_01_2();
    }
    #[cfg(feature = "day02")]
    {
        day_02_1();
        day_02_2();
    }
    #[cfg(feature = "day03")]
    {
        day_03_1();
        day_03_2();
    }
}
