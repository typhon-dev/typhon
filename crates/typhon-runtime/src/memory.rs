//! Memory management for the Typhon runtime.

use std::ptr;

/// Memory manager for Typhon objects.
#[derive(Clone, Copy, Debug)]
pub struct MemoryManager;

impl MemoryManager {
    /// Create a new memory manager.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Allocate memory for an object.
    #[expect(
        clippy::needless_pass_by_ref_mut,
        clippy::unused_self,
        reason = "Allocation requires exclusive access to the heap once the allocator is implemented."
    )]
    pub const fn allocate(&mut self, _size: usize) -> *mut u8 {
        // TODO: This is just a placeholder implementation
        ptr::null_mut()
    }

    /// Collect garbage (unused objects).
    #[expect(
        clippy::needless_pass_by_ref_mut,
        clippy::unused_self,
        reason = "Collection requires exclusive access to the heap once the collector is implemented."
    )]
    pub const fn collect_garbage(&mut self) {
        // TODO: Placeholder for GC implementation
    }
}

impl Default for MemoryManager {
    fn default() -> Self {
        Self::new()
    }
}

/// A simple reference counter for tracking object references.
#[derive(Clone, Copy, Debug)]
pub struct RefCounter {
    count: usize,
}

impl RefCounter {
    /// Create a new reference counter with a count of 1.
    #[must_use]
    pub const fn new() -> Self {
        Self { count: 1 }
    }

    /// Get the current reference count.
    #[must_use]
    pub const fn count(self) -> usize {
        self.count
    }

    /// Decrement the reference count and return true if the count reached zero.
    pub const fn dec(&mut self) -> bool {
        if self.count > 0 {
            self.count -= 1;
        }

        self.count == 0
    }

    /// Increment the reference count.
    pub const fn inc(&mut self) {
        self.count += 1;
    }
}

impl Default for RefCounter {
    fn default() -> Self {
        Self::new()
    }
}
