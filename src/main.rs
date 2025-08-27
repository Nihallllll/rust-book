use std::io;

enum Temp {
    Celsius,
    Fahrenheit,
}

fn main() {
    let mut x = String::new();
    println!("Input temperature : ");
    io::stdin().read_line(&mut x).expect("decimal value required");
    let temp: f32 = x.trim().parse().expect("Not a valid number");

    let mut y = String::new();
    println!("Convert to (C/F) : ");
    io::stdin().read_line(&mut y).expect("input required");
    let choice = y.trim().to_lowercase();

    match choice.as_str() {
        "c" => {
            // convert Fahrenheit → Celsius
            let res = (temp - 32.0) * 5.0 / 9.0;
            println!("{temp}°F = {res:.2}°C");
        }
        "f" => {
            // convert Celsius → Fahrenheit
            let res = (temp * 9.0 / 5.0) + 32.0;
            println!("{temp}°C = {res:.2}°F");
        }
        _ => {
            println!("Invalid choice! Please enter 'C' or 'F'.");
        }
    }
}
