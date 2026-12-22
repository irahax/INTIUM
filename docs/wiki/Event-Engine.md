# Event Engine

## Current implementation

A bounded FIFO queue primitive with explicit capacity and overflow result. It is not a complete event loop or reactor.

## Why bounded queues?

Unbounded queues can turn overload into memory exhaustion. Capacity and overflow behavior must be explicit; silently dropping lifecycle events would make manager state unreliable.

## Not implemented

No epoll/io_uring reactor, timer wheel, prioritization, coalescing, multi-consumer fan-out, cross-process backpressure, or fairness guarantees.

## Future requirements

Define event taxonomy and versioning, payload limits, per-class overflow policy, cancellation and shutdown behavior, monotonic deadlines, deterministic tests, and queue/latency metrics.

Inspect `crates/intium-core/src/events.rs` when changing the primitive.
