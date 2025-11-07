
use add_two;

pub mod adder {
    pub fn add_two(a: i32) -> i32 {
        a + 2
    }
}

pub fn add_three(a: i32) -> i32 {
    add_two::add_two(a as u64) as i32 + 1
}
