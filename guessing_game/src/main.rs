use std::io;
use rand::Rng;
use std::cmp::Ordering;
fn main() {
    println!("Guess the number ??");
   
    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("The Secret number is  : {secret_number}");
    
    loop {
        
        println!("Input a number between 1 - 100  :");
            let mut guess : String = String::new();
        
            io::stdin()
            .read_line(&mut guess)
            .expect("dont do this bro");

        println!("You guessed : {guess} ");
        //converting string to number 
        let guess: u32 = guess.trim().parse().expect("Please type a number!");
        
        // let guess: u32 = match guess.trim().parse() {
        //     Ok(num) => num,        //using Result enum
        //     Err(_) => continue,
        // };
        //Pattern match 
        match guess.cmp(&secret_number){
             Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {println!("You win!") ; return;}
        }
    }
}
