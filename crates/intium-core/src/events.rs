//! Bounded event delivery primitives.

use std::collections::VecDeque;

/// Event categories emitted by the development engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventKind {
    /// A unit entered a new lifecycle state.
    StateChanged {
        /// Previous lifecycle state.
        from: String,
        /// New lifecycle state.
        to: String,
    },
    /// A planned job was queued.
    JobQueued,
    /// A job completed successfully.
    JobCompleted,
    /// A job failed.
    JobFailed {
        /// Human-readable failure reason.
        reason: String,
    },
}

/// One event associated with a unit identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeEvent {
    /// Unit or synthetic transaction identifier.
    pub unit: String,
    /// Event payload.
    pub kind: EventKind,
}

/// Fixed-capacity FIFO queue; producers receive the event back on overflow.
#[derive(Debug)]
pub struct EventQueue {
    capacity: usize,
    queue: VecDeque<RuntimeEvent>,
}

impl EventQueue {
    /// Construct a queue with a non-zero maximum number of pending events.
    pub fn with_capacity(capacity: usize) -> Option<Self> {
        (capacity > 0).then(|| Self {
            capacity,
            queue: VecDeque::with_capacity(capacity),
        })
    }

    /// Attempt to enqueue an event without blocking or allocating beyond capacity.
    pub fn try_push(&mut self, event: RuntimeEvent) -> Result<(), RuntimeEvent> {
        if self.queue.len() >= self.capacity {
            return Err(event);
        }
        self.queue.push_back(event);
        Ok(())
    }

    /// Remove the oldest pending event.
    pub fn pop(&mut self) -> Option<RuntimeEvent> {
        self.queue.pop_front()
    }

    /// Number of currently queued events.
    pub fn len(&self) -> usize {
        self.queue.len()
    }

    /// Whether the queue currently contains no events.
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    /// Maximum pending event count.
    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(unit: &str) -> RuntimeEvent {
        RuntimeEvent {
            unit: unit.to_owned(),
            kind: EventKind::JobQueued,
        }
    }

    #[test]
    fn queue_is_fifo_and_bounded() {
        let mut queue = EventQueue::with_capacity(1).expect("non-zero capacity");
        queue
            .try_push(event("a.service"))
            .expect("first event fits");
        let rejected = queue
            .try_push(event("b.service"))
            .expect_err("second event overflows");
        assert_eq!(rejected.unit, "b.service");
        assert_eq!(queue.pop().expect("queued event").unit, "a.service");
        assert!(queue.is_empty());
    }

    #[test]
    fn zero_capacity_is_rejected() {
        assert!(EventQueue::with_capacity(0).is_none());
    }
}
