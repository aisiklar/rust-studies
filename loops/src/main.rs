fn main() {
    println!("Hello, world! Loops");
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                println!("in if block #1");
                break;
            }
            if count == 2 {
                println!("in if block #2");
                break 'counting_up;
            };

            println!("in here #3");

            remaining -= 1;
        }
        println!("in here #4 count++ ");
        count += 1;
    }
    println!("End count = {count}");

    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("the value is: {element}");
    }
    for number in (1..4).rev() {
        println!("{number}!");
    }
    println!("LIFTOFF!!!");

    // let mut counter = 0;

    // let result = loop {
    //     counter += 1;

    //     println!("counter {counter}");

    //     if counter == 10 {
    //         // break counter * 2;
    //         break "hello result";
    //         // break 13;
    //     }
    // };

    // println!("The result is {result}");
}
