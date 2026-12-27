# Axum Starter

A minimal [cargo-generate](https://github.com/cargo-generate/cargo-generate) template for Rust web apps using Axum, Askama, Tracing, and optional SQLite via SQLx.

## Usage

Install `cargo-generate` if you don't have it yet:

```bash
cargo install cargo-generate
```

Create a new project from this template:

```bash
cargo generate --git https://github.com/Matipolit/Axum-starter.git
```

You will be prompted for a project name and whether to include SQLite (`use_sqlite`).

### Run the generated app

```bash
cd <your-project-name>
cargo run
```

The server listens on `http://127.0.0.1:3000` with `RUST_LOG=info` by default.

If you enabled SQLite, set `DATABASE_URL` (e.g., in a `.env` file) to connect—the database file is created automatically and migrations in `migrations/` run on startup:

```bash
DATABASE_URL=sqlite:data.db cargo run
```
