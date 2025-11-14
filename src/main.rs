use std::cell::RefCell;

fn main() {
    let v = RefCell::new(vec![1, 2, 3]);
    let v1 = v.borrow_mut();
    let n = &v1[0];
    println!("{n}");
    // v.borrow_mut().push(0);
    println!("{n}");

    let mut v3 = v.borrow_mut();
    let mut v2 = v.borrow_mut();
    v3.push(0);
    v2.push(0);
}
