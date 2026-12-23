fn main() {
    println!("Hello, world!");
    let x = return_five();
    println!("x is {x}");
    println!("9 + 1 is {} and 7+1 is {} ", { plus_one(9) }, {
        plus_one(7)
    });
    let number = 6;
    if number {
        println!("condition was true");
    } else {
        println!("condition was false");
    }
}

fn return_five() -> i32 {
    5
}

fn plus_one(x: i32) -> i32 {
    x + 1
}
