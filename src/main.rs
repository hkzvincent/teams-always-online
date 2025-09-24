use enigo::{Enigo, Mouse, Settings};
use std::thread;
use std::time::Duration;

fn main() {
    // Create a new Enigo instance, which is the main entry point for mouse control.
    let mut enigo = Enigo::new(&Settings::default()).expect("Failed to initialize Enigo");

    // Define the interval for the mouse movement.
    let wait_duration = Duration::from_secs(180);

    println!("Mouse Jiggler is running.");
    println!("Your mouse will be moved by 1 pixel every 3 minutes.");
    println!("Press Ctrl+C to exit.");

    // Start an infinite loop to keep the program running.
    loop {
        // Pause the execution for the specified duration.
        thread::sleep(wait_duration);

        // Get the current mouse coordinates.
        // The location is returned as a tuple (x, y).
        let (x, y) = enigo.location().expect("Failed to get mouse location");

        // Calculate the new position by adding 1 pixel to both x and y.
        let new_x = x + 1;
        let new_y = y + 1;

        // Move the mouse cursor to the new absolute position.
        enigo.move_mouse(new_x, new_y, enigo::Coordinate::Abs).expect("Failed to move mouse");

        // Print a confirmation message to the console.
        println!("Mouse moved to ({}, {})", new_x, new_y);
    }
}

