# API Gateway

Lightweight Rust API Gateway that exposes private APIs using the same route shape as Next.js `/api/[...routes]`.

## Overview

- Routes are exposed like Next.js: e.g. a request to `/api/user/login` is handled by `src/routes/user.rs` → calls business logic in `src/controllers/user.rs`.
- Follows project conventions:
  - Routes in `src/routes/` (only wire handlers)
  - Controllers in `src/controllers/` (business logic)
  - Env parsing in `src/config.rs`
  - Typed errors via `AppError` and mapped to HTTP responses

## Quick start — Install Rust & toolchain

1. Install Rust using:

   ```
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

   Make sure that you customize the installation and answer **No** when it asks to modify the Path.

2. Once successfully done, add the Path variable to `.zshrc`:

   - Open `.zshrc` with: `nano ~/.zshrc`
   - Add: `export PATH="$HOME/.cargo/bin:$PATH"` to `.zshrc`

3. Check if the installation was successful using:

   ```
   rustc --version
   ```

   If that doesn't work right away, use:

   ```
   source $HOME/.cargo/env
   ```

   Then rerun `rustc --version`.

4. Optional nice-to-haves:
   ```
   rustup component add rustfmt clippy
   cargo install cargo-watch
   ```

## Build & run

- Fetch deps and run dev server:
  ```
  cargo run
  ```
- Build release:
  ```
  cargo build --release
  ```
- Run tests:
  ```
  cargo test
  ```

## Route & Controller pattern

- Add route files in `src/routes/` and wire them in `src/routes/mod.rs`.
- Implement business logic in `src/controllers/` and export from `src/controllers/mod.rs`.

Example: `src/routes/mod.rs`

```rust
pub mod health;
pub mod user;

use axum::Router;

pub fn router() -> Router {
        Router::new()
                .route("/api/health", axum::routing::get(health::health))
                .merge(user::router())
}
```

Example: `src/routes/user.rs` (route wiring)

```rust
use axum::{Router, routing::post};
use crate::controllers::user as user_ctrl;

pub fn router() -> Router {
        Router::new()
                .route("/api/user/login", post(user_ctrl::login_handler))
}
```

Example: `src/controllers/user.rs` (controller)

```rust
use crate::errors::AppError;

pub async fn login_handler(/* axum extractors */) -> Result<impl axum::response::IntoResponse, AppError> {
        // call business logic, return Result<T, AppError>
        Ok(/* response */)
}
```

## Next.js-style usage

- Client-side requests can map 1:1 to this gateway:
  - Next.js: `fetch('/api/user/login', { method: 'POST', body })`
  - Gateway: `POST /api/user/login` → `src/routes/user.rs` → `src/controllers/user.rs`

## Config & env vars

- All env access goes through `src/config.rs`. Add, parse and validate new env vars there.
- Example `.env` (create at repo root if needed):
  ```
  SERVER_ADDR=127.0.0.1:3000
  PRIVATE_API_URL=https://internal-api.local
  ```
- Load with `dotenv` or env loader used in `src/config.rs`.

## Error handling

- Use typed error enum `AppError` (e.g. `NotFound`, `BadRequest`, `Internal(#[from] anyhow::Error)`).
- Implement `axum::response::IntoResponse` for `AppError` to map errors to HTTP status + JSON-safe message.
- Log internal details, return safe client messages.

Quick pattern:

```rust
#[derive(thiserror::Error, Debug)]
pub enum AppError {
    #[error("not found")] NotFound,
    #[error("internal error")] Internal(#[from] anyhow::Error),
}
impl axum::response::IntoResponse for AppError { /* map statuses */ }
```

## Tests

- Unit tests for controllers (business logic).
- Integration tests for routes (spin up server, exercise endpoints).
- Cover error cases and missing/invalid env vars.

## Developer tips

- Keep routes thin; controllers do work.
- Update `src/routes/mod.rs` and `src/controllers/mod.rs` when adding files.
- Run `cargo watch -x run` for iterative dev if installed.

## Troubleshooting

- If build fails: run `cargo clean` then `cargo build` and ensure rust toolchain is stable.
- Check `.env` and `src/config.rs` parsing.

License and contribution guidelines: add your org's standard docs.

Enjoy building — map your Next.js `/api/*` calls directly to Rust handlers for better control and performance.
