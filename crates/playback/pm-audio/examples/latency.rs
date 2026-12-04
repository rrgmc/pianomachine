//! Opens the default output and reports, over a few seconds, how far behind its reports the audio
//! is heard: the device's output latency and the lag the screen allows for
//! ([`pm_audio::Shared::heard_lag_us`]).
//!
//! `cargo run --release -p pm-audio --example latency -- [SECONDS]`

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use pm_audio::AudioOutput;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let seconds: u64 = std::env::args().nth(1).map_or(Ok(3), |s| s.parse())?;
    let audio = AudioOutput::open()?;
    println!("sample rate {} Hz", audio.sample_rate());
    // The first callbacks come while the stream starts; leave them out.
    std::thread::sleep(Duration::from_millis(300));
    let shared = audio.shared();
    let (mut latency, mut lag) = (Vec::new(), Vec::new());
    let end = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < end {
        latency.push(shared.output_latency_us.load(Ordering::Relaxed));
        lag.push(shared.heard_lag_us.load(Ordering::Relaxed));
        std::thread::sleep(Duration::from_millis(2));
    }
    report("output latency", &mut latency);
    report("heard lag", &mut lag);
    Ok(())
}

/// Prints the least, the median and the most of `values`, in milliseconds.
fn report(name: &str, values: &mut [u64]) {
    values.sort_unstable();
    let ms = |us: u64| us as f64 / 1000.0;
    let (Some(least), Some(most)) = (values.first(), values.last()) else {
        println!("{name}: no reports");
        return;
    };
    let median = values[values.len() / 2];
    println!(
        "{name}: least {:.1} ms, median {:.1} ms, most {:.1} ms",
        ms(*least),
        ms(median),
        ms(*most)
    );
}
