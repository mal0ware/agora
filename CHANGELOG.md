# Changelog

Dates and entries come from the commit history.

## Unreleased

- The command line refuses a mistyped option, where before it ran without it. `synth --symbols 0` is an error message instead of a panic.

## 2026-11-24

- Controlled benchmark: pinned core, warm-up, ten interleaved rounds, with machine load recorded.
- Open-addressing order index, batched replay, checked handles.
- Analysis of the executions that skip the queue.

## 2026-11-23

- Order book, matching engine, ITCH 5.0 parser, replay, synthetic stream and reproduce scripts.
