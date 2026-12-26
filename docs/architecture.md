# Architecture

```
ITCH file -> itch.rs (frames, parse) -> replay.rs (books + checks) -> report.rs -> results/
                                            |            |
                                        index.rs      book.rs <- engine.rs <- synth.rs
```

- `itch.rs` reads length-prefixed frames and parses all message types, and can encode them again for tests.
- `replay.rs` applies the feed to one book per stock. The exchange has already matched the orders, so replay only does what the messages say, and counts anything that does not add up.
- `index.rs` maps an order reference to its place in a book. It holds the open-addressing table and the two alternatives the benchmark compares it with.
- `book.rs` is one instrument's book with a first-in-first-out queue at each price.
- `engine.rs` is a matching engine on the same book. The replay does not use it; the synthetic generator and the property tests do.
- `priority.rs` looks at executions that did not hit the oldest order.
- `hist.rs` and `pin.rs` are the latency clock and CPU pinning for `agora bench`.

Method and message offsets are in [PAPER.md](../PAPER.md).
