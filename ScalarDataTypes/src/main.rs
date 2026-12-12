fn main() {
    let x: i8 = 5;
    println!("The value of x is {}", x);

    let y: u8 = 10;
    println!("The value of y is {}", y);

    /* 
     * This is a floating-point variable example
     * f32 is a 32-bit floating-point type
     * f64 is a 64-bit floating-point type
     * f64 is default for floating-point numbers
     */
    let decimal: f32 = 3.14;
    println!("The value of decimal is {}", decimal);

    let hex: i32 = 0xFF;
    println!("The value of hex is {}", hex);

    let octal: i32 = 0o77;
    println!("The value of octal is {}", octal);

    let binary: i32 = 0b1010;
    println!("The value of binary is {}", binary);

    /* 
     * This is a byte variable example
     * A byte is an 8-bit unsigned integer
     * what represents a byte in Rust
     * It is represented using the `b` prefix followed by a character in single quotes, e.g., `b'A'`
     */

    let byte = b'A';
    println!("The value of byte is {}", byte);

    /* 
     * This is a character variable example
     * A character represents a single Unicode scalar value
     * It is represented using single quotes, e.g., 'A'
     */
    let character: char = 'A';
    println!("The value of character is {}", character);

    let boolean: bool = true;
    println!("The value of boolean is {}", boolean);    
    let boolean_false: bool = false;
    println!("The value of boolean_false is {}", boolean_false);

}
