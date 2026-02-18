use std::ffi::OsStr;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use clap::Parser;
use flate2::read::GzDecoder;

mod cache;
use cache::{AccessType, Cache};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Set the block size in bytes. Must be a power of two.
    #[arg(short, long, default_value_t = 32, value_parser = power_of_two)]
    block_size: usize,

    /// Set the associativity. Must be a power of two.
    #[arg(short, long, default_value_t = 1, value_parser = power_of_two)]
    associativity: usize,

    /// Set the cache size in kilobytes (kB). Must be a power of two.
    #[arg(short, long, default_value_t = 32, value_parser = power_of_two)]
    size: usize,

    /// Set the cache miss penalty.
    #[arg(short, long, default_value_t = 30)]
    miss_penalty: u64,

    /// Input file path.
    #[arg(required = true)]
    path: PathBuf,
}

// Parse the string as a `usize` and validate that it's a power of two.
fn power_of_two(arg: &str) -> Result<usize> {
    let num: usize = arg.parse()?;
    if num.is_power_of_two() {
        Ok(num)
    } else {
        Err(format!("{num} is not a power of two").into())
    }
}

fn open_input(path: &Path) -> Result<Box<dyn BufRead>> {
    let file = File::open(path)?;
    if path.extension() == Some(OsStr::new("gz")) {
        Ok(Box::new(BufReader::new(GzDecoder::new(file))))
    } else {
        Ok(Box::new(BufReader::new(file)))
    }
}

fn main() -> Result<()> {
    let args = Args::parse();

    if (args.size * 1024) % (args.block_size * args.associativity) != 0 {
        let err = format!("Cache size {} bytes is not a multiple of block size {} times associativity {}",
            args.size * 1024,
            args.block_size,
            args.associativity,
        );
        return Err(err.into());
    }

    println!("Cache parameters:");
    println!("    Cache Size                 {:>10} kB", args.size);
    println!("    Cache Associativity        {:>10}", args.associativity);
    println!("    Cache Block Size           {:>10} bytes", args.block_size);
    println!("    Miss penalty               {:>10} cycles", args.miss_penalty);
    println!();

    let mut cache = Cache::new(args.size * 1024, args.block_size, args.associativity, args.miss_penalty);
    let input = open_input(&args.path)?;

    for line in input.lines() {
        let line = line?;
        let parts: Vec<&str> = line.split(' ').collect();
        if parts.len() != 4 || parts[0] != "#" {
            return Err(format!("Unexpected input line: {line}").into());
        }
        let load_store = match parts[1].parse::<u32>()? {
            0 => AccessType::Load,
            1 => AccessType::Store,
            n => return Err(format!("Unexpected load/store value: {n}").into()),
        };
        let addr = u32::from_str_radix(parts[2], 16)?;
        let ic: u64 = parts[3].parse()?;
        cache.access(load_store, addr, ic);
    }



    println!("Simulation results:");
    println!("    execution time             {:>10} cycles", cache.execution_time());
    println!("    instructions               {:>10}", cache.instruction_count());
    println!("    memory accesses            {:>10}", cache.memory_accesses());
    println!("    overall miss rate          {:>10.2}", cache.overall_miss_rate());
    println!("    load miss rate             {:>10.2}", cache.load_miss_rate());
    println!("    CPI                        {:>10.2}", cache.cycles_per_instruction());
    println!("    average memory access time {:>10.2} cycles", cache.average_memory_access_time());
    println!("    dirty evictions            {:>10}", cache.dirty_evictions());
    println!("    load_misses                {:>10}", cache.load_misses());
    println!("    store_misses               {:>10}", cache.store_misses());
    println!("    load_hits                  {:>10}", cache.load_hits());
    println!("    store_hits                 {:>10}", cache.store_hits());

    Ok(())
}
