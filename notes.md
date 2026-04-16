## Quickstart
### Example
```rs
use std::io;

fn main() {
    println!("Guess, the number!");
    println!("Input, the number");
    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read");
    println!("You Guessed {guess}");
}
```

### Run
1. Compile the file.  `rustc hello_world.rs`
2. run directly `./hello_world`

- compiling the file is important to reflect code changes.
- extension is .rs
- First, println! calls a Rust macro. If it had called a function instead, it would be entered as println (without the !). Using a ! means that you’re calling a macro instead of a normal function and that macros don’t always follow the same rules as functions.

- Second, you see the "Hello, world!" string. We pass this string as an argument to println!, and the string is printed to the screen.

- Third, we end the line with a semicolon (;), which indicates that this expression is over, and the next one is ready to begin. Most lines of Rust code end with a semicolon.

### Cargo
- Cargo is Rust’s build system and package manager
- setting up new project and run
```rs
$ cargo new guessing_game
$ cd guessing_game
$ cargo run
```
- project structure - 
A standard Cargo project uses a strict convention-based structure: 
```rs
    |- Cargo.toml (metadata/dependencies)
    |- Cargo.lock (lockfile)
    |- src/
        |- /main.rs is for binary projects, 
        |- /lib.rs for library projects,
        |- /bin/ holds extra executables
            |- /another-exe 
    |- tests/ integration tests
    |- examples/ sample code


```

### Standard input/output library
```rs
// import
use std::io;

// input: The stdin function returns an instance of std::io::Stdin
io::stdin()     
// output
print!()  or println!()

// get input from the user
// returns with a newline
.read_line()

// & indicates that this argument is a reference and write &mut guess rather than &guess to make it mutable. 
.read_line(&mut x)

// handling potential failure
.expect("Failed to read");

```

### Result
- read_line return `Result` which can be `Err` or `Ok`

- Use `use` instead of `import`
### Conventions
- Use an underscore to separate them. For example, use hello_world.rs rather than helloworld.rs.
- Opening curly bracket on the same line as the function declaration, adding one space in between.

# Match
- to compare and all possible values should be covered
```rs
use std::cmp::Ordering;
match guess.cmp(&secret_num){
    Ordering::Equal => {
        println!("You won!");
        break;
    },
    Ordering::Less => println!("Secret number is bigger!"),
    Ordering::Greater => println!("Secret number is smaller!")
}

```
## Data Types 
- Giving type is necessary in case of variables but in constants it is okay not to give type.
## Statements
1. `let` statement to create the variable
- let apples = 5; // immutable
- let mut bananas = 5; // mutable

2. `Constants` 
- convention is constant value is written in capital 
- cannot be a result of some function
- naming convention: Uppercase with underscores

## Variables and Mutability
- Add a `mut` to make a variable mutable
- If you try to reassign a variable without making it mutable it will throw an error.

## Shadowing 
- shadow a variable by using the same variable’s name and repeating the use of the let keyword
- data type can also be changed
- if Scope ends, the effect of shadowing also ends.

```rs
let x = 5;
println!("The value of x is: {x}"); // this will be 5

// shadowing x
let x = x + 1;
println!("The value of x is: {x}"); // this will be 6
```
## Data Type
- you can write adding underscores between numbers if bigger.
- u8, u32, for 32 type string and int
- by default i32, if we go out of range it will give error.
- float has two options, f32 and f64 (singlle and double precision).


Array vs Tuple

- tuple can have different value , Array cannot.



### Functions
- function name should be snake case
```rs
fn function_name(){

}
```

- a function should have one task.

In Rust:

a + b → returns value
a + b; → returns () (unit)

### Control flows and loop
- Rust has three kinds of loops: loop, while, and for.
- match is like switch in c++
