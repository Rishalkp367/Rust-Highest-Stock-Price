// Highest Stock Price
// Return the highest stock price from a list of weekly stock prices.
// MaxStacks,Structures,Vectors

struct MaxStack {
    main_stack: Vec<i32>,
    max_stack: Vec<i32>,
}

impl MaxStack {
    fn new() -> Self {
        MaxStack {
            main_stack: Vec::new(),
            max_stack: Vec::new(),
        }
    }

    fn push(&mut self, value: i32) {
        self.main_stack.push(value);
        if !self.max_stack.is_empty() && self.max_stack.last().unwrap() > &value {
            self.max_stack.push(*self.max_stack.last().unwrap());
        } else {
            self.max_stack.push(value);
        }
    }

    fn pop(&mut self) {
        self.main_stack.pop();
        self.max_stack.pop();
    }

    fn get_max(&self) -> i32 {
        *self.max_stack.last().unwrap()
    }
}
fn main() {
    let mut stack = MaxStack::new();
    stack.push(100);
    stack.push(80);
    stack.push(120);
    stack.push(90);
    stack.push(150);
    stack.push(130);
    stack.push(170);
    stack.push(110);
    println!("Highest stock price: {}", stack.get_max());

    println!("Popping top stock price.");
    stack.pop();
    println!("Highest stock price after pop: {}", stack.get_max());

    println!("Popping top stock price.");
    stack.pop();
    println!("Highest stock price after pop: {}", stack.get_max());
}
