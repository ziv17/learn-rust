// use std::collections::HashMap;
// use std::collections::hash_map::Entry;

// use std::fs::File;
// use std::io::{self, Read};

use learn_rust::add_three;

// fn read_username_from_file() -> Result<String, io::Error> {
//     let mut username = String::new();
//     File::open("hello.txt")?.read_to_string(&mut username)?;
//     Ok(username)
// }

fn f(x: i32) -> i32 {
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_f() -> Result<(), String> {
        assert_eq!(f(2), 2);
        if f(2) != 2 {
            return Err("f(2) != 2".to_string());
        }
        Ok(())
    }
}

fn main() {
    f(3);
    let r = add_three(2);
    println!("{r}.");
    // let username = read_username_from_file();
    // let mut h: HashMap<char, Vec<usize>> = HashMap::new();

    // for (i, c) in "hello!".chars().enumerate() {
    //     let en: Entry<'_, char, Vec<usize>> = h.entry(c);
    //     println!("{en:?}");
    //     let v: &mut Vec<usize> = en.or_insert(Vec::new());
    //     println!("{v:?}");
    //     h.entry(c).or_insert(Vec::new()).push(i);
    //     println!("h:{h:?}");
    // println!("{h.entry(c).or_insert(Vec::new())}");
    // let e: &mut Vec<usize> = h.entry(c);
    // let d = e.or_insert(Vec::new());
    // let d.push(i);
}
