/*fn main() {
    let  mut x: i8 = 10;
    
    for i  in 0..1000 {
        x = x + 100 ;
    }
    print!("x = {}", x);
    
}  */   
/*fn main() {
    let is_even: bool =true;
    if (is_even) {
    println!("the number is even ")
    }
    else if ! is_even {
        println!("the number is odd")
    }
} */

/* 
fn main() {
    for i in  0..10 {
        print!("{}", i);
    }
}
    */
/* 
    fn main() {
    let a = 10;
    let b = 5;

    println!("Addition: {}", a + b);
    println!("Subtraction: {}", a - b);
    println!("Multiplication: {}", a * b);
    println!("Division: {}", a / b);
    println!("Remainder: {}", a % b);
}
    */
    /* 
    fn main() {
    let a = 10;
    let b = 20;

    println!("{}", a > b);
    println!("{}", a < b);
    println!("{}",                        */
/* 
    fn main() {
        stack_fn();
        heap_fn();
        update_string();

    }

    fn stack_fn() {
        let a  =10; 
        let b  =20;
        let c = a+b;
        print!("stack function : The sum of {} and {} is {}",a,b,c);
      }
    fn heap_fn() {
            let  s1  = String::from("Hello");
            let  s2 =String::from("World");
            let  combined =  format!("{} {}",s1,s2);
            print!("heap function : Combined string is '{}'",combined);

    }  
    fn update_string(){
        let mut S = String::from("Initial String");
        println!("Before update: {}",S);

        S.push_str("and someadditional text ");
        println!("After update: {}",S);
*/
/* 
    fn main() {
        // Variable
        // - Imutable  by defAULT
        // - Use mut key to make it mutable 
        let mut x = 5;
        x += 1;
        print!("x = {}",x);
    }
    */
    /* 
    fn main() {
        let x = 5;
        let y= 6;
        let z = x+y;
        println!("{x} + {y} = {z}");
    }
    */
/* 
    fn main() {
        //Scalar  data types that represent a single value

        //signed integers
        let i=8;
        let i= -4;
        let i2=-4;
        let i3 = 10;
        //Unsigned integers
        let u8=23;
        let u1 = 10; 
        //Boolean
        //Character
        //Type Conversion 
        let i = -1;
        let u= i as u32 ;
        print!("{i} as u32 = {u}");

        //MIN AND MAX VALUES
        let i_min = i32::MIN;
        let u_max = u32::MAX;
        print!("i max: {i_min}");
        print!("u min: {u_max}");

    }
    */
/* 
    fn main() {
        let mut x = u32::MAX;
        x  += 1;

        println!("u32 max: {}, x: {}", u32::MAX, x);


        //u32::checked_add - return None on overflow
        let x = u32::checked_add(2, 4);
        print!("checked_add: {:?}",x);
        //u32::Wrapping_add  - explicity allow overflow
        let x = u32::wrapping_add(u32::MAX, 1);
        print!("Wrapping_add: {:?}",x);
    }
    */
      fn main() {
        let mut x = u32::MAX;
        x  += 1;

        println!("u32 max: {}, x: {}", u32::MAX, x);


        //u32::checked_add - return None on overflow
        let x = u32::checked_add(2, 4);
        print!("checked_add: {:?}",x);
        //u32::Wrapping_add  - explicity allow overflow
        let x = u32::wrapping_add(u32::MAX, 1);
        print!("Wrapping_add: {:?}",x);
    }    


































































/* 

    fn main() {
      
use soroban_sdk::{contract, contractimpl, symbol_short, Env};

#[contract]
pub struct CounterContract;

#[contractimpl]
impl CounterContract {

    // Increase counter by 1
    pub fn increment(env: Env) -> u32 {
        let key = symbol_short!("COUNT");

        let count: u32 = env.storage()
            .instance()
            .get(&key)
            .unwrap_or(0);

        let new_count = count + 1;

        env.storage()
            .instance()
            .set(&key, &new_count);

        new_count
    }

    // Read current counter
    pub fn get_count(env: Env) -> u32 {
        let key = symbol_short!("COUNT");

        env.storage()
            .instance()
            .get(&key)
            .unwrap_or(0)
    }

    // Reset counter
    pub fn reset(env: Env) {
        let key = symbol_short!("COUNT");

        env.storage()
            .instance()
            .set(&key, &0u32);
    }
}

    }
    */

    /*fn main() {
    let  mut x: i8 = 10;
    
    for i  in 0..1000 {
        x = x + 100 ;
    }
    print!("x = {}", x);
    
}  */   
/*fn main() {
    let is_even: bool =true;
    if (is_even) {
    println!("the number is even ")
    }
    else if ! is_even {
        println!("the number is odd")
    }
} */

/* 
fn main() {
    for i in  0..10 {
        print!("{}", i);
    }
}
    */
/* 
    fn main() {
    let a = 10;
    let b = 5;

    println!("Addition: {}", a + b);
    println!("Subtraction: {}", a - b);
    println!("Multiplication: {}", a * b);
    println!("Division: {}", a / b);
    println!("Remainder: {}", a % b);
}
    */
    /* 
    fn main() {
    let a = 10;
    let b = 20;

    println!("{}", a > b);
    println!("{}", a < b);
    println!("{}",                        */
/* 
    fn main() {
        stack_fn();
        heap_fn();
        update_string();

    }

    fn stack_fn() {
        let a  =10; 
        let b  =20;
        let c = a+b;
        print!("stack function : The sum of {} and {} is {}",a,b,c);
      }
    fn heap_fn() {
            let  s1  = String::from("Hello");
            let  s2 =String::from("World");
            let  combined =  format!("{} {}",s1,s2);
            print!("heap function : Combined string is '{}'",combined);

    }  
    fn update_string(){
        let mut S = String::from("Initial String");
        println!("Before update: {}",S);

        S.push_str("and someadditional text ");
        println!("After update: {}",S);
*/
/* 
    fn main() {
        // Variable
        // - Imutable  by defAULT
        // - Use mut key to make it mutable 
        let mut x = 5;
        x += 1;
        print!("x = {}",x);
    }
    */
    /* 
    fn main() {
        let x = 5;
        let y= 6;
        let z = x+y;
        println!("{x} + {y} = {z}");
    }
    */
/* 
    fn main() {
        //Scalar  data types that represent a single value

        //signed integers
        let i=8;
        let i= -4;
        let i2=-4;
        let i3 = 10;
        //Unsigned integers
        let u8=23;
        let u1 = 10; 
        //Boolean
        //Character
        //Type Conversion 
        let i = -1;
        let u= i as u32 ;
        print!("{i} as u32 = {u}");

        //MIN AND MAX VALUES
        let i_min = i32::MIN;
        let u_max = u32::MAX;
        print!("i max: {i_min}");
        print!("u min: {u_max}");

    }
    */
/* 
    fn main() {
        let mut x = u32::MAX;
        x  += 1;

        println!("u32 max: {}, x: {}", u32::MAX, x);


        //u32::checked_add - return None on overflow
        let x = u32::checked_add(2, 4);
        print!("checked_add: {:?}",x);
        //u32::Wrapping_add  - explicity allow overflow
        let x = u32::wrapping_add(u32::MAX, 1);
        print!("Wrapping_add: {:?}",x);
    }
    */
      fn main() {
        let mut x = u32::MAX;
        x  += 1;

        println!("u32 max: {}, x: {}", u32::MAX, x);


        //u32::checked_add - return None on overflow
        let x = u32::checked_add(2, 4);
        print!("checked_add: {:?}",x);
        //u32::Wrapping_add  - explicity allow overflow
        let x = u32::wrapping_add(u32::MAX, 1);
        print!("Wrapping_add: {:?}",x);
    }    




































































    fn main() {
      
use soroban_sdk::{contract, contractimpl, symbol_short, Env};

#[contract]
pub struct CounterContract;

#[contractimpl]
impl CounterContract {

    // Increase counter by 1
    pub fn increment(env: Env) -> u32 {
        let key = symbol_short!("COUNT");

        let count: u32 = env.storage()
            .instance()
            .get(&key)
            .unwrap_or(0);

        let new_count = count + 1;

        env.storage()
            .instance()
            .set(&key, &new_count);

        new_count
    }

    // Read current counter
    pub fn get_count(env: Env) -> u32 {
        let key = symbol_short!("COUNT");

        env.storage()
            .instance()
            .get(&key)
            .unwrap_or(0)
    }

    // Reset counter
    pub fn reset(env: Env) {
        let key = symbol_short!("COUNT");

        env.storage()
            .instance()
            .set(&key, &0u32);
    }
}

    }