#![feature(current_thread_id)]

use std::{
    env::args,
    sync::{Arc, RwLock},
    thread::{self, JoinHandle},
    time::Instant,
};

trait Prime {
    fn is_prime(self) -> bool;
    fn is_prime2(self) -> bool;
    fn is_prime_multi(self, chunk_size: Option<u128>, cpus: Option<u128>) -> bool;
}

impl Prime for u128 {
    fn is_prime(self) -> bool {
        let num = self;
        if num <= 1 {
            false
        } else {
            let mut i = 2;
            while i * i <= num {
                if num % i == 0 {
                    return false;
                }
                i += 1;
            }
            true
        }
    }

    fn is_prime2(self) -> bool {
        let num = self;
        match num {
            0 | 1 => false,
            num => {
                let mut i = 2;
                while i * i <= num {
                    if num % i == 0 {
                        return false;
                    }
                    i += 1;
                }
                true
            }
        }
    }

    fn is_prime_multi(self, chunk_size: Option<u128>, cpus: Option<u128>) -> bool {
        let num = self;
        if num <= 1 {
            false
        } else if num == 2 {
            true
        } else {
            let mut handles: Vec<JoinHandle<bool>> = Vec::new();
            let done = Arc::new(RwLock::new(false));
            // u128::MAX can fit in an f32 with 0 precision, so no fear here of that.
            let root = (num as f32).sqrt().ceil() as u128;
            let cpus = cpus.unwrap_or(5);

            let start = Instant::now();
            let chunk_size: u128 = (root / cpus).max(chunk_size.unwrap_or(200));
            if cfg!(feature = "tracing") {
                println!("Cpus: {}, Root: {}", cpus, root);
                println!("Chunk size: {} - {}", (root / cpus), chunk_size);
            }

            for i in 0..cpus {
                let min = (chunk_size * i).max(2);
                if min > root {
                    break;
                }
                let max = chunk_size * (i + 1);
                let done = done.clone();

                handles.push(thread::spawn(move || {
                    let id = thread::current_id();
                    if cfg!(feature = "tracing") {
                        println!(
                            "[{:?}] Starting thread looking for {}: m: {}, max: {}, root: {}, chunk_size: {}",
                            id, num, min, max, root, chunk_size
                        );
                    }
                    let mut i = min;
                    loop {
                        if i * i > num || i > max {
                            if cfg!(feature = "tracing") {
                                println!("[{:?}] Thread done with true",  id);
                            }
                            return true;
                        }
                        if *done.read().unwrap() {
                            if cfg!(feature = "tracing") {
                                println!("[{:?}] Thread aborting", id);
                            }
                            return true;
                        }
                        if num % i == 0 {
                            *(done.write().unwrap()) = true;
                            if cfg!(feature = "tracing") {
                                println!("[{:?}] Thread done with false", id);
                            }
                            return false;
                        }
                        i += 1;
                    }
                }));
            }
            let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
            if cfg!(feature = "tracing") {
                let duration = start.elapsed();
                println!("Completed checking {}: {:?}", num, duration);
            }
            !results.iter().any(|res| *res == false)
        }
    }
}

fn main() {
    let _max = if let Some(input) = args().nth(1) {
        input.parse().unwrap()
    } else {
        10_000
    };
    let chunk_size = if let Some(input) = args().nth(2) {
        input.parse().unwrap()
    } else {
        100
    };
    let cpus = if let Some(input) = args().nth(3) {
        let cpus: u128 = input.parse().unwrap();
        cpus.min(std::thread::available_parallelism().unwrap().get() as u128)
    } else {
        1
    };
    let nums: [u128; _] = [
        29_996_224_275_833,         // 1_000_000_000_000'th prime
        18_446_744_073_709_551_615, // MAX u64
        18_446_744_073_709_551_557, // First prime under MAX u64 - On my machine this took 242s
    ];
    nums.iter().for_each(|n| {
        println!(
            "{} is prime? {}",
            n,
            n.is_prime_multi(Some(chunk_size), Some(cpus))
        );
    });
}
