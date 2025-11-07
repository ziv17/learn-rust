
pub fn add_one(x: i32) -> i32 {
    x + 1
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_one() {
        assert_eq!(3, add_one(2));
    }
    fn test_add() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
