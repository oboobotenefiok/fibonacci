/*As at the time of publishing this(Monday: May 11th, 2026), I don't know how to handle bigInt in Rust that much... I don't want to use usize(architecture) as I don't also understand it deeply. The program panicked when I tried very large numbers with it. I may rewrite this in future.*/

fn fibonacci() {
    println!("Please type in your number");
    let nth = get_nth();
    println!("Your Fib number is {}", fib_num(nth))
}

fn get_nth() -> u128 {
    loop {
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .expect("Please type in something");
        
        let input: u128 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Do type a whole number");
                continue;
            }
        };
        return input;
    }
}

fn fib_num(nth: u128) -> u128 {
    if nth == 0 {
        return 0;
    }
    if nth == 1 {
        return 1;
    }
    
    let mut prev = 0;  // F(0)
    let mut curr = 1;  // F(1)
    let mut index = 1;
    
    while index < nth {
        let next = prev + curr;
        prev = curr;
        curr = next;
        index += 1;
    }
    
    curr
}

fn main() {
    fibonacci();
}

