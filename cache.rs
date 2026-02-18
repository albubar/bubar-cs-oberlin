/// Every cache access is either a `Load` or a `Store`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessType {
    Load,
    Store,
}

#[derive(Clone)]
struct CacheBlock {
    valid: bool,
    tag: u32,
    dirty: bool,
    lru: u64,
}

/// The `Cache` struct maintains both the state of the cache as well as any
/// data necessary to report the statistics.
pub struct Cache {
    // Cache configuration
    block_size: usize,
    associativity: usize,
    num_sets: usize,
    miss_penalty: u64,

    offset_bits: u32,
    index_bits: u32,

    // Cache data structure: sets → ways
    sets: Vec<Vec<CacheBlock>>,

    // LRU timestamp
    lru_clock: u64,

    // Statistics
    total_cycles: u64,
    instruction_count: u64,
    memory_accesses: u64,

    load_hits: u64,
    load_misses: u64,
    store_hits: u64,
    store_misses: u64,

    dirty_evictions: u64,
}

impl Cache {
    /// Create a new cache with the given `size` and `block_size` in bytes
    /// with the given `associativity` and penalty for a cache miss in cycles.
    pub fn new(size: usize, block_size: usize, associativity: usize, miss_penalty: u64) -> Self {
        let num_sets = size / (block_size * associativity);
        let offset_bits = block_size.trailing_zeros();
        let index_bits = num_sets.trailing_zeros();

        let empty_block = CacheBlock {
            valid: false,
            tag: 0,
            dirty: false,
            lru: 0,
        };

        let sets = vec![vec![empty_block; associativity]; num_sets];

        Cache {
            block_size,
            associativity,
            num_sets,
            miss_penalty,
            offset_bits,
            index_bits,
            sets,
            lru_clock: 0,

            total_cycles: 0,
            instruction_count: 0,
            memory_accesses: 0,

            load_hits: 0,
            load_misses: 0,
            store_hits: 0,
            store_misses: 0,

            dirty_evictions: 0,
        }
    }

    /// Handle a single cache access.
    pub fn access(&mut self, access_type: AccessType, address: u32, instruction_count: u64) {
    // Count instructions and base execution time
    self.instruction_count += instruction_count;
    self.total_cycles += instruction_count;

    // Count memory access
    self.memory_accesses += 1;

    // Decode address
    let set_index =
        ((address >> self.offset_bits) & ((1 << self.index_bits) - 1)) as usize;
    let tag = address >> (self.offset_bits + self.index_bits);

    let set = &mut self.sets[set_index];

    // Search for hit
    if let Some(block) = set.iter_mut().find(|b| b.valid && b.tag == tag) {
        // HIT
        match access_type {
            AccessType::Load => self.load_hits += 1,
            AccessType::Store => {
                self.store_hits += 1;
                block.dirty = true;
            }
        }

        self.lru_clock += 1;
        block.lru = self.lru_clock;
        return;
    }

    // MISS
    match access_type {
        AccessType::Load => self.load_misses += 1,
        AccessType::Store => self.store_misses += 1,
    }

    // Miss penalty applies to BOTH loads and stores
    self.total_cycles += self.miss_penalty;

    // Find victim (invalid preferred, otherwise LRU)
    let victim = set
        .iter_mut()
        .min_by_key(|b| if b.valid { b.lru } else { 0 })
        .unwrap();

    if victim.valid && victim.dirty {
        self.total_cycles += 2;
        self.dirty_evictions += 1;
    }

    // Replace block
    self.lru_clock += 1;
    *victim = CacheBlock {
        valid: true,
        tag,
        dirty: access_type == AccessType::Store,
        lru: self.lru_clock,
    };
}

    /// Returns the execution time in cycles.
    pub fn execution_time(&self) -> u64 {
        self.total_cycles
    }

    /// Returns the number of executed instructions.
    pub fn instruction_count(&self) -> u64 {
        self.instruction_count
    }

    /// Returns the number of memory accesses.
    pub fn memory_accesses(&self) -> u64 {
        self.memory_accesses
    }

    /// Returns the overall miss rate.
    pub fn overall_miss_rate(&self) -> f64 {
        let misses = self.load_misses + self.store_misses;
        misses as f64 / self.memory_accesses as f64
    }

    /// Returns the load miss rate.
    pub fn load_miss_rate(&self) -> f64 {
        self.load_misses as f64 / (self.load_hits + self.load_misses) as f64
    }

    /// Returns the average number of cycles per instruction (CPI).
    pub fn cycles_per_instruction(&self) -> f64 {
        self.total_cycles as f64 / self.instruction_count as f64
    }

    /// Returns the average memory access time (AMAT).
    pub fn average_memory_access_time(&self) -> f64 {
        if self.memory_accesses == 0 {
            return 0.0;
        }

        let total_misses = self.load_misses + self.store_misses;

        let extra_memory_cycles =
            total_misses * self.miss_penalty
            + self.dirty_evictions * 2;

        extra_memory_cycles as f64 / self.memory_accesses as f64
    }




    /// Returns the number of dirty blocks evicted from the cache.
    pub fn dirty_evictions(&self) -> u64 {
        self.dirty_evictions
    }

    /// Returns the number of `Load` accesses that missed in the cache.
    pub fn load_misses(&self) -> u64 {
        self.load_misses
    }

    /// Returns the number of `Store` accesses that missed in the cache.
    pub fn store_misses(&self) -> u64 {
        self.store_misses
    }

    /// Returns the number of `Load` accesses that hit in the cache.
    pub fn load_hits(&self) -> u64 {
        self.load_hits
    }

    /// Returns the number of `Store` accesses that hit in the cache.
    pub fn store_hits(&self) -> u64 {
        self.store_hits
    }
}


#[cfg(test)]
mod test {
    use super::*;
    
    fn run_test_trace(cache: &mut Cache) {
        use AccessType::*;
        cache.access(Load, 0x7fffed80, 1);
        cache.access(Load, 0x10010000, 10);
        cache.access(Load, 0x10010060, 3);
        cache.access(Store, 0x10010030, 4);
        cache.access(Load, 0x10010004, 6);
        cache.access(Load, 0x10010064, 3);
        cache.access(Store, 0x10010034, 4);
    }

    #[test]
    fn test_trace() {
        let mut cache = Cache::new(32*1024, 32, 4, 30);

        run_test_trace(&mut cache);

        assert_eq!(cache.instruction_count(), 31);
        assert_eq!(cache.execution_time(), 151);
        assert_eq!(cache.memory_accesses(), 7);
        assert_eq!(cache.load_misses(), 3);
        assert_eq!(cache.store_misses(), 1);
        assert_eq!(cache.load_hits(), 2);
        assert_eq!(cache.store_hits(), 1);
    }
}
