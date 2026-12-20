# домФинансы

Simple Home Financial Manager

This project is the Rust port of the final version of домФинансы.
The original prototype version was developed in Python using websocket and JSON
for sending messages and events. This version reimplements in Rust the domain
layer and the server, with the intention of using QT/Tauri for the frontend.

## Project context (from vault)

**Project:** PJ_01809 — Gestor financiero / domfinansy  
**Type:** Estudio (study)  
**Status:** Active  
**Started:** 2026-09-23

**Objective:** Create a home financial manager that allows synchronization of
expenses and income for a household.

**Why:** To facilitate home financial management and be able to manage savings.

## Tech

- Language: Rust (edition 2024)
- Serialization: serde
- Dates and times: chrono
- Identifiers: uuid (v7)

## Structure

It is a Cargo workspace with two crates:

- `domain`: domain model of the home financial manager. Defines entities
  `Home`, `Shop`, `User`, `Ownership`, `Priority`, and `Role`.
- `domserver`: application server.

## Pending tasks

- [ ] Resolve critical expense update incident (INC-20261016-1911).
- [ ] Login screen (backlog).
- [ ] Account creation screen (backlog).
- [ ] Deployment verification: Postgres, NFS, HTTPS, backups, and secrets.

## Build and run

From the workspace root:

```bash
cargo build
cargo run -p domserver
```
