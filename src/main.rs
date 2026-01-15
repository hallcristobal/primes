#![feature(mpmc_channel)]
#![feature(current_thread_id)]

use std::{thread::JoinHandle, time::Instant};

static mut CPU_CORES: usize = 1;

trait Prime {
    fn is_prime(self) -> bool;
}

impl Prime for u128 {
    fn is_prime(self) -> bool {
        let num = self;
        match num {
            0 | 1 => false,
            2 => true,
            num => {
                let (tx, rx) = std::sync::mpmc::sync_channel::<bool>(1);
                let root = (num as f32).sqrt().trunc() as u128;
                let cpus = unsafe { CPU_CORES } as u128;
                let chunk_size: u128 = root / cpus;
                let start = Instant::now();

                let handles = (0..cpus)
                    .map(|iter| {
                        let rx = rx.clone();
                        let tx = tx.clone();
                        std::thread::spawn(move || {
                            let start = Instant::now();
                            let thread_id = std::thread::current_id();
                            let mut i = 3.max(chunk_size * iter);
                            let end = chunk_size * (iter + 1);
                            let mut iterations: u128 = 1;

                            println!("[{:?}] Starting loop for {} to {}", thread_id, i, end);
                            while i <= end && i * i <= num {
                                if rx.is_full() {
                                    println!("[{:?}] Loop is aborting.", thread_id);
                                    return;
                                }

                                if num % i == 0 {
                                    let duration = start.elapsed();
                                    println!(
                                        "[{:?}] Loop finished with - false. {:?} ({:.3}/s)",
                                        thread_id,
                                        duration,
                                        (iterations as f32 / duration.as_secs_f32())
                                    );
                                    return tx.send(false).unwrap();
                                }
                                i += 1;
                                iterations += 1;
                            }

                            let duration = start.elapsed();
                            println!(
                                "[{:?}] Loop finished with - true. {:?} ({:.3}/sec)",
                                thread_id,
                                duration,
                                (iterations as f32 / duration.as_secs_f32())
                            );
                        })
                    })
                    .collect::<Vec<JoinHandle<()>>>();

                for handle in handles {
                    if let Err(e) = handle.join() {
                        eprintln!("Error joining handle: {:?}", e.downcast_ref::<&str>());
                    }
                }

                let res = if rx.is_full() {
                    match rx.recv() {
                        Ok(res) => res,
                        Err(e) => {
                            eprintln!("Error: {:?}", e);
                            true
                        }
                    }
                } else {
                    true
                };
                let duration = start.elapsed();
                println!(
                    r"Finished checking if {} was prime:
    > Square Root: {}
    > Duration: {:?}
    > Chunk Size: {}
    > CPUS: {}
    > Iterations / Second: {:.4}",
                    num,
                    root,
                    duration,
                    chunk_size,
                    cpus,
                    (root as f32 / duration.as_secs_f32())
                );
                res
            }
        }
    }
}

fn main() {
    println!("Hello, world!");
    unsafe {
        CPU_CORES = std::thread::available_parallelism()
            .expect("We failed to get CPU count ????")
            .get();
    }
    println!("Running paralell with {} CPUs", unsafe { CPU_CORES });
    let nums: [u128; _] = [
        29_996_224_275_833,
        18_446_744_073_709_551_557,
        18_446_744_073_709_551_615,
    ];
    nums.iter().for_each(|n| {
        println!("{} is prime? {}", n, n.is_prime());
    });
}
