//! # Mutex Shared State
//!
//! In this exercise, you will use `Arc<Mutex<T>>` to safely share and modify data between multiple threads.
//!
//! ## Concepts
//! - `Mutex<T>` mutex protects shared data
//! - `Arc<T>` atomic reference counting enables cross-thread sharing
//! - `lock()` acquires the lock and accesses data

use std::sync::{Arc, Mutex};
use std::thread;

/// Increment a counter concurrently using `n_threads` threads.
/// Each thread increments the counter `count_per_thread` times.
/// Returns the final counter value.
///
/// Hint: Use `Arc<Mutex<usize>>` as the shared counter.
pub fn concurrent_counter(n_threads: usize, count_per_thread: usize) -> usize {
    
    let counter = Arc::new(Mutex::new(0_usize));
    
    let mut v = vec![];

    for _ in 0..n_threads {
        // create a clone of counter so each worker owns its own counter
        let current_cnt = Arc::clone(&counter);
        
        let h1 = thread::spawn(move || {
            // first to get the lock, it return a std::sync::MutexGuard<'_, usize>
            // We need use dereference to get the value
            let mut cnt: std::sync::MutexGuard<'_, usize> = current_cnt.lock().unwrap();
            
            for _ in 0..count_per_thread {
                *cnt += 1;
            }
        });
        v.push(h1);
    };
    for h in v{
        h.join().unwrap();
    }
    // NOTE: count_per_thread is a usize, and usize implements Copy.
    // If a value’s type implements Copy, using it by value creates 
    // a copy and leaves the original usable.
    // The `move` closure then takes ownership of that new handle.
    let a = 5_usize;
    let b = a; // Copies the value from a into b.
    println!("{a} {b}"); // Both are still usable.

    let result = *counter.lock().unwrap();
    result
}

/// Add elements to a shared vector concurrently using multiple threads.
/// Each thread pushes its own id (0..n_threads) to the vector.
/// Returns the sorted vector.
///
/// Hint: Use `Arc<Mutex<Vec<usize>>>`.
pub fn concurrent_collect(n_threads: usize) -> Vec<usize> {
    // TODO: Create Arc<Mutex<Vec<usize>>>
    let v = Arc::new(Mutex::new(vec![]));
    let mut hs = vec![];

    for id in 0..n_threads {
        let v_owned = Arc::clone(&v);

        let h = thread::spawn(move ||{
            let mut vec = v_owned.lock().unwrap();
            // Rust automatically dereferences the MutexGuard during a method call
            // So we don't need to use (*vec).push(id).
            vec.push(id);
        });
        hs.push(h);
    }

    for h in hs{
        h.join().unwrap();
    };

    // vec has not implement the Copy, and if we use
    // let result = *v.lock().unwrap(); 
    // it will move the vector out through the guard which failed.
    let mut result = {
        let mut guard = v.lock().unwrap();
        std::mem::take(&mut *guard)
    };
    result.sort_unstable();
    result

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_counter_single_thread() {
        assert_eq!(concurrent_counter(1, 100), 100);
    }

    #[test]
    fn test_counter_multi_thread() {
        assert_eq!(concurrent_counter(10, 100), 1000);
    }

    #[test]
    fn test_counter_zero() {
        assert_eq!(concurrent_counter(5, 0), 0);
    }

    #[test]
    fn test_collect() {
        let result = concurrent_collect(5);
        assert_eq!(result, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn test_collect_single() {
        assert_eq!(concurrent_collect(1), vec![0]);
    }
}
