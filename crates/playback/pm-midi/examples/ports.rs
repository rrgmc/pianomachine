//! Prints the MIDI outputs and inputs the system reports, as `--midi-out` and `--midi-in` match
//! them and the app's keys cycle through them.
//!
//! `cargo run -p pm-midi --example ports`

use pm_midi::Midi;

fn main() {
    print_list("Outputs", Midi::outputs());
    print_list("Inputs", Midi::inputs());
}

fn print_list(title: &str, names: Vec<String>) {
    println!("{title}:");
    if names.is_empty() {
        println!("  none");
    }
    for name in names {
        println!("  {name}");
    }
}
