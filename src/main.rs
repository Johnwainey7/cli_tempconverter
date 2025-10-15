use std::io;

fn main() {
    println!("====Temperature Converter====\n");

    //Get input Temperature
    println!("Enter temperature value:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    let temp: f64 = input.trim().parse().expect("Invalid number");

    //Get input scale
    println!("Enter current scale (C/F/K):");
    let mut scale = String::new();
    io::stdin().read_line(&mut scale).expect("Failed to read input");
    let scale = scale.trim().to_uppercase();

    //Perform conversion and display results
    match scale.as_str() {
        "C" => {
            let fahrenheit = celsius_to_fahrenheit(temp);
            let kelvin = celsius_to_kelvin(temp);
            println!("{:.2}°C = {:.2}°F = {:.2}K", temp, fahrenheit, kelvin);
        },
        "F" => {
            let celsius = fahrenheit_to_celsius(temp);
            let kelvin = celsius_to_kelvin(celsius);
            println!("{:.2}°F = {:.2}°C = {:.2}K", temp, celsius, kelvin);
        },
        "K" => {
            let celsius = kelvin_to_celsius(temp);
            let fahrenheit = celsius_to_fahrenheit(celsius);
            println!("{:.2}K = {:.2}°C = {:.2}°F", temp, celsius, fahrenheit);
        },
        _ => println!("Invalid scale. Please enter C, F, or K."),
    }
}

//TODO: implement these conversion functions
fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    (celsius * 9.0 / 5.0) + 32.0
}

fn celsius_to_kelvin(celsius: f64) -> f64 {
    celsius + 273.15
}

fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

fn kelvin_to_celsius(kelvin: f64) -> f64 {
    kelvin - 273.15
}       