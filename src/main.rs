use std::env;

#[derive(Clone, Copy)]
struct Entry {
    key: u64,
    inserted: u64,
    touched: u64,
    frequency: u64,
}

#[derive(Default)]
struct Stats {
    hits: u64,
    misses: u64,
}

fn usage() {
    println!("Usage: cache-sim [--capacity N] [--length N] [--seed N]\n\
              Simulate FIFO, LRU and LFU on the same deterministic synthetic trace.");
}

fn simulate(trace: &[u64], capacity: usize, policy: &str) -> Stats {
    let mut cache: Vec<Entry> = Vec::new();
    let mut stats = Stats::default();
    for (tick, &key) in trace.iter().enumerate() {
        let now = tick as u64;
        if let Some(entry) = cache.iter_mut().find(|entry| entry.key == key) {
            stats.hits += 1;
            entry.touched = now;
            entry.frequency += 1;
            continue;
        }
        stats.misses += 1;
        if cache.len() == capacity {
            let victim = match policy {
                "FIFO" => cache.iter().enumerate().min_by_key(|(_, entry)| entry.inserted),
                "LRU" => cache.iter().enumerate().min_by_key(|(_, entry)| entry.touched),
                _ => cache.iter().enumerate().min_by_key(|(_, entry)| (entry.frequency, entry.touched)),
            }.map(|(index, _)| index).unwrap();
            cache.remove(victim);
        }
        cache.push(Entry { key, inserted: now, touched: now, frequency: 1 });
    }
    stats
}

fn main() {
    let mut capacity = 4usize;
    let mut length = 100usize;
    let mut seed = 0x5eed_u64;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = match arg.as_str() {
            "--help" | "-h" => { usage(); return; }
            "--capacity" => args.next(),
            "--length" => args.next(),
            "--seed" => args.next(),
            _ => { eprintln!("unknown argument: {arg}"); usage(); std::process::exit(2); }
        };
        let Some(value) = value else { eprintln!("{arg} requires a value"); std::process::exit(2); };
        let parsed = match value.parse::<u64>() {
            Ok(number) => number,
            Err(_) => { eprintln!("invalid number for {arg}"); std::process::exit(2); }
        };
        match arg.as_str() {
            "--capacity" if parsed > 0 && parsed <= 1_000_000 => capacity = parsed as usize,
            "--length" if parsed > 0 && parsed <= 10_000_000 => length = parsed as usize,
            "--seed" => seed = parsed,
            "--capacity" => { eprintln!("capacity must be 1..1000000"); std::process::exit(2); }
            "--length" => { eprintln!("length must be 1..10000000"); std::process::exit(2); }
            _ => unreachable!(),
        }
    }

    let mut state = seed;
    let trace: Vec<u64> = (0..length).map(|i| {
        // A small hot set mixed with deterministic pseudo-random accesses.
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        if i % 4 == 0 { (i % 7) as u64 } else { (state >> 32) % 32 }
    }).collect();
    println!("Trace: {length} accesses, capacity: {capacity}, seed: {seed}");
    for policy in ["FIFO", "LRU", "LFU"] {
        let stats = simulate(&trace, capacity, policy);
        let rate = stats.hits as f64 * 100.0 / length as f64;
        println!("{policy}: hits={} misses={} hit-rate={rate:.2}%", stats.hits, stats.misses);
    }
}
