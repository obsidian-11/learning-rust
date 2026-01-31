fn main() {
    let x: i32 = 100;
    println!("This is x: {}", x);

    let greeting: String = String::from("Hello rust!");

    println!("{}", greeting);

    let is_even: bool = false;

    if is_even {
        println!("The number is even!")
    } else {
        println!("The number is odd!")
    }

    for i in 0..10{
        print!("{}\n",i);
    }
}
