use std::io;

fn add(a:i32,b:i32) -> i32 {
    a + b
}
fn subtract(a:i32,b:i32) -> i32 {
    a - b
}
fn divide(a:i32,b:i32) -> i32 {
    a / b
}
fn multiply(a:i32,b:i32) -> i32 {
    a * b
}

fn main() {
    println!("Hey, lets calculate");

    loop{
        let mut a = String::new();
        let mut b = String::new();
        let mut c = String::new();

        println!("Number 1");
        io::stdin()
            .read_line(&mut a)
            .expect("Failed to read");

        println!("Number 2");
        io::stdin()
            .read_line(&mut b)
            .expect("Failed to read");

        println!("Choose options:");
        println!(" option 1: add");
        println!(" option 2: subtract");
        println!(" option 3: divide");
        println!(" option 4: multiply");
        println!(" option 5: EXIT");

        io::stdin()
            .read_line(&mut c)
            .expect("Failed to read");

        let a:i32 = match a.trim().parse(){
            Ok(num)=>num,
            Err(_) => continue,
        };
        let b:i32 = b.trim().parse().expect("Input a number");
        let c:i32 = c.trim().parse().expect("Input an option");

        // if else 

        // if c == 1 {
        //     println!("Sum {}", add(a,b));
        // } else if c == 2 {
        //     println!("Res {}", subtract(a,b));
        // } else if c == 3 {
        //     if b == 0 {
        //         println!("Cannot divide by zero");
        //     } else {
        //         println!("Res {}", divide(a,b));
        //     }
        // } else if c == 4 {
        //     println!("Res {}", multiply(a,b));
        // } else {
        //     println!("EXIT");
        //     break;
        // }



        // use can use match also, its like switch in C++
        match c {
            1 => println!("Sum: {}", add(a,b)),
            2 => println!("Result: {}", subtract(a,b)),
            3 => {
                if b == 0 {
                    println!("Cannot divide by zero");
                } else {
                    println!("Result: {}", divide(a,b));
                }
            },
            4 => println!("Result: {}", multiply(a,b)),
            5 => {
                println!("Exiting...");
                break;
            },
            _ => println!("Invalid option"),
        }
    }
}