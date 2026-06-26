readme

# ChainClash Stellar TCG Contract

An immutable match wager and competitive escrow smart contract written in Rust for Soroban (Stellar Ecosystem).

## Core Architecture
- *Problem*: Traditional online trading card games utilize isolated game servers that trap asset ownership and leave competitive match prize tracking prone to systemic error or administrator manipulation.
- *Solution*: Securely pool match-entry token wagers using a decentralized escrow system, deploying automated token balance settlements triggered explicitly by the authenticated server oracle.

## Project Details
- *Timeline*: 4-Week Hackathon Framework
- *Stellar Native Integrations*: Soroban Smart Contracts, Token Asset Framework
- *Vision*: To bring equitable asset sovereignty and programmatic competitive rewards back to esports competitors globally.

## Setup & Deployment Instructions

### Prerequisites
- Rust Engine toolchain (rustup 1.26+)
- Soroban CLI Target Environment (soroban-cli 20.0.0+)
- WebAssembly Compiling target: wasm32-unknown-unknown

### 1. Project Compilation
Build the system dependencies and output the optimized .wasm binary:
```bash
soroban contract build
```

## Deployed Contract

| Field | Value |
|-------|-------|
| Contract ID | `CBJCS3WLATYOH3XDGABXBOY52ZUD77Z6CBHYSUT6B7IMH47I4GN6UTIV` |
| Network | testnet |
| Explorer | [View on stellar.expert](https://stellar.expert/explorer/testnet/contract/CBJCS3WLATYOH3XDGABXBOY52ZUD77Z6CBHYSUT6B7IMH47I4GN6UTIV) |
| Deploy Tx | [View transaction](https://stellar.expert/explorer/testnet/tx/a7b64fad926884e9c84b7f92ab793d40e2de52b4799d8c506e5fb009a16f1ae5) |
| Deployed | 2026-06-26 08:07:40 UTC |
| Wallet | freighter (`GCOV…TX7G`) |

![Screenshot 2026-06-26 161112.png](./assets/Screenshot%202026-06-26%20161112.png)