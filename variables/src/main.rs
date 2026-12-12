fn main() {
    //**
     * This is a mutable variable example
     * without mut, this would cause a compile-time error because x is immutable
     */
    let mut x = 5;
    println!("The value of x is {}", x);

    x=6;
    println!("The value of x is {}", x);

    /**
     * This is a constant variable example
     * Constants are always immutable and must have a type annotation
     */
    
    const Y: i32 = 10;
    println!("The value of Y is {}", Y);
}
