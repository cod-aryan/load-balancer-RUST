# ⚡ load-balancer-RUST: High-Performance Rust Load Balancer

A lightweight, multi-threaded HTTP reverse proxy and load balancer built from scratch in Rust. It intercepts incoming TCP connections on a central port and forwards them across a pool of backend servers using a Round-Robin scheduling algorithm.

## Features

- **Concurrent Multi-Threading:** Spawns native OS threads to process incoming connections simultaneously without blocking the main event loop.
- **Thread-Safe State Management:** Utilizes Atomic Reference Counting (`Arc`) and Mutual Exclusion (`Mutex`) to safely cycle backend nodes across concurrent execution paths without data races.
- **Bidirectional Streaming:** Efficiently pipes raw HTTP chunk buffers up to 8KB directly between client and backend streams.
- **Color-Coded Telemetry:** Formatted terminal logging using the `colored` crate to trace operational routing states in real time.

## Tech Stack

- **Language:** Rust (Stable)
- **Standard Library:** `std::net` (TCP networking), `std::sync` (Concurrency controls)
- **Dependencies:** `colored` (Terminal styling)

---

## Getting Started

### 1. Set Up Mock Backends
To see the load balancer distribute traffic, spin up a few mock instances using Netcat (`nc`) in separate terminal windows:
```bash
nc -l 8001
nc -l 8002
nc -l 8003